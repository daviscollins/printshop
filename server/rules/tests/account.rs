//! Reading the Bambu account, as far as the rules decide it. What it asks for and when is in compare/cases/account/.

use jiff::tz::TimeZone;
use rules::account::{News, Status, email, email_and_code, may_send_code, token_in};
use rules::care::account::NewPrints;
use rules::json::Object;
use rules::shop::{Effects, Event, File, Next, Shop};
use rules::time::{DAY, HOUR, Moment, Time};
use rules::updates::Here;
use rules::view::guest::GuestState;
use rules::view::state::Site;
use serde_json::{Value, json};

const NOW: f64 = 1_798_600_000.0;

fn apply(shop: &mut Shop, event: Event) -> Effects {
    let mut moment = Moment { now: Time(NOW), zone: &TimeZone::UTC, random: &mut |bytes| bytes.fill(7) };
    shop.apply(event, &mut moment).unwrap()
}

fn tell(shop: &mut Shop, news: News) -> Effects {
    apply(shop, Event::Account(news))
}

fn failed(is_expired: bool) -> News {
    News::Failed { problem: "x".to_owned(), is_expired }
}

fn object(value: Value) -> Object {
    value.as_object().unwrap().clone()
}

#[test]
fn past_prints_are_being_read_only_from_signing_in_until_they_were() {
    let mut shop = Shop::default();
    assert!(!shop.cloud.reading);
    let effects = apply(&mut shop, Event::AccountSignedIn { token: "x".to_owned() });
    assert_eq!(effects.next, [Next::AskBambu]);
    for news in [News::Asking, News::Spools(vec![]), News::Prints(Default::default())] {
        tell(&mut shop, news);
        assert!(shop.cloud.reading);
    }
    assert_eq!((shop.cloud.status, shop.cloud.count, shop.cloud.last), (Status::Ok, Some(0), Time(NOW)));
    tell(&mut shop, News::PrintsRead); // the ideas can take a while after this
    assert!(!shop.cloud.reading);
}

#[test]
fn it_ends_when_it_fails_or_nobody_is_signed_in() {
    for news in [failed(false), failed(true), News::SignedOut] {
        let mut shop = Shop::default();
        apply(&mut shop, Event::AccountWanted);
        if !matches!(news, News::SignedOut) {
            tell(&mut shop, News::Asking);
        }
        tell(&mut shop, news);
        assert!(!shop.cloud.reading && !shop.cloud.is_asked, "{:?}", shop.cloud);
    }
}

#[test]
fn asking_again_meanwhile_goes_on() {
    for end in [News::PrintsRead, failed(false)] {
        let mut shop = Shop::default();
        apply(&mut shop, Event::AccountWanted);
        tell(&mut shop, News::Asking);
        apply(&mut shop, Event::AccountWanted);
        tell(&mut shop, end);
        assert!(shop.cloud.reading && shop.cloud.is_asked);
    }
}

#[test]
fn whats_there_stays_when_reading_fails() {
    let mut shop = Shop::default();
    let entry = object(json!({"id": 1, "filamentVendor": "Bambu Lab", "filamentName": "PLA Basic", "netWeight": 700}));
    assert!(tell(&mut shop, News::Spools(vec![entry.clone()])).save.contains(&File::Library));
    assert!(tell(&mut shop, News::Spools(vec![entry])).save.is_empty(), "nothing new");
    tell(&mut shop, failed(true));
    assert_eq!((shop.cloud.status, &*shop.cloud.error, shop.cloud.count), (Status::Expired, "x", Some(1)));
    assert_eq!(shop.library.spools.len(), 1);
}

#[test]
fn signing_in_keeps_only_the_token() {
    let reply = json!({"accessToken": "secret-token", "expiresIn": 90 * 86400});
    let (token, days) = token_in(&reply).unwrap();
    assert_eq!(days, Some(90));
    let mut shop = Shop::default();
    let effects = apply(&mut shop, Event::AccountSignedIn { token });
    assert!(effects.save.contains(&File::Account));
    let kept = shop.contents(File::Account).unwrap();
    assert_eq!(kept, json!({"token": "secret-token", "saved": Time(NOW).date(&TimeZone::UTC)}));
}

#[test]
fn authenticator_accounts_are_not_supported() {
    assert!(token_in(&json!({"loginType": "tfa"})).unwrap_err().contains("authenticator"));
    assert_eq!(token_in(&json!({})).unwrap_err(), "Bambu didn't accept that code");
}

#[test]
fn a_code_at_most_once_a_minute() {
    let sent = Some(Time(NOW));
    assert!(may_send_code(None, Time(NOW)).is_ok());
    assert!(may_send_code(sent, Time(NOW + 59.0)).is_err());
    assert!(may_send_code(sent, Time(NOW + 60.0)).is_ok());
}

#[test]
fn what_it_needs_for_signing_in() {
    assert_eq!(email(&object(json!({"email": " a@example.com "}))).unwrap(), "a@example.com");
    for wrong in ["", "a", "a@example", "a b@example.com"] {
        assert!(email(&object(json!({"email": wrong}))).is_err());
    }
    assert!(email_and_code(&object(json!({"email": "a@example.com", "code": " "}))).is_err());
}

/// How many pages it asks for.
fn read_history(shop: &mut Shop, tasks: &[Value]) -> usize {
    let (mut new, mut asked) = (NewPrints::default(), 0);
    loop {
        asked += 1;
        let after = new.path().split_once("&after=").map_or(u64::MAX, |(_, after)| after.parse().unwrap());
        let older = tasks.iter().filter(|task| task["id"].as_u64().unwrap() < after);
        let page = json!({"hits": older.take(50).collect::<Vec<_>>()});
        if !new.take(&page, &shop.history, &TimeZone::UTC) {
            break;
        }
    }
    tell(shop, News::Prints(new.found));
    asked
}

#[test]
fn history_is_only_read_as_far_as_it_is_new() {
    let iso = |at: f64| Time(at).format("%Y-%m-%dT%H:%M:%SZ", &TimeZone::UTC);
    let task = |day: u32| {
        let start = NOW - f64::from(day + 1) * DAY;
        json!({"id": 120 - day, "title": "x", "status": 2, "startTime": iso(start), "endTime": iso(start + HOUR)})
    };
    let tasks: Vec<Value> = (0..120).map(task).collect();
    let mut shop = Shop::default();
    assert_eq!(read_history(&mut shop, &tasks), 4); // 50, 50, 20 and an empty page
    assert_eq!(read_history(&mut shop, &tasks), 1);
    assert_eq!(shop.history.iter().count(), 120);
}

#[test]
fn guests_dont_hear_that_past_prints_are_being_read() {
    let mut shop = Shop::default();
    apply(&mut shop, Event::AccountSignedIn { token: "x".to_owned() });
    let state = |shop: &Shop| {
        let moment = Moment { now: Time(NOW), zone: &TimeZone::UTC, random: &mut |bytes| bytes.fill(7) };
        shop.state(Site { host: "", has_local_https: false, here: &Here::default() }, &moment)
    };
    assert_eq!(json!(state(&shop))["cloud"]["reading"], true);
    let seen = json!(GuestState::new(state(&shop), |_| true));
    assert_eq!((&seen["cloud"]["reading"], &seen["cloud"]["status"]), (&json!(false), &json!("off")));
}
