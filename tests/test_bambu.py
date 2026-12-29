import support  # noqa: F401  (puts the app on the path)

import json
import unittest
from unittest import mock

from printshop import bambu
from printshop.bambu import BambuAccount, CloudError, LoginExpired


class Stop(Exception):
    pass


class PastPrintsTest(support.TestInFolder):
    """Whether the page can say that no past prints were found, or has to say that they're still being read."""

    def setUp(self):
        super().setUp()
        self.care, self.ideas = mock.Mock(), mock.Mock()
        self.account = BambuAccount(self.folder, mock.Mock(), self.care, self.ideas)
        for name, value in (("fetch_spools", []), ("spool_sync", None), ("log", None)):
            patch = mock.patch.object(bambu, name, mock.Mock(return_value=value))
            setattr(self, name, patch.start())
            self.addCleanup(patch.stop)

    def reading(self):
        return self.account.view()["reading"]

    def once(self):
        """One round of following the account."""
        with mock.patch.object(self.account.asked, "wait", side_effect=Stop), self.assertRaises(Stop):
            self.account.run()

    def sign_in(self):
        (self.folder / "bambu.json").write_text(json.dumps({"token": "x"}))
        self.account.sync_soon()

    def test_only_from_signing_in_until_they_were_read(self):
        self.assertFalse(self.reading())
        self.sign_in()
        self.assertTrue(self.reading())
        self.care.fetch_history.side_effect = lambda call: self.assertTrue(self.reading())
        self.ideas.sync.side_effect = lambda call: self.assertFalse(self.reading())  # which can take a while
        self.once()
        self.assertFalse(self.reading())
        self.log.assert_not_called()

    def test_it_ends_when_it_fails(self):
        for what in (self.fetch_spools, self.care.fetch_history):
            for error in (CloudError("x"), LoginExpired("x"), ValueError("x")):
                with self.subTest(error=error):
                    what.side_effect = error
                    self.sign_in()
                    self.once()
                    self.assertFalse(self.reading())
                    what.side_effect = None

    def test_it_ends_with_nobody_signed_in(self):
        self.account.sync_soon()
        self.once()
        self.assertFalse(self.reading())

    def test_asking_again_meanwhile_goes_on(self):
        self.sign_in()
        self.care.fetch_history.side_effect = lambda call: self.account.sync_soon()
        self.once()
        self.assertTrue(self.reading())


if __name__ == "__main__":
    unittest.main()
