import { beforeEach, expect, test, vi } from "vitest";

/** A browser's history, which works out where a step back goes when it's asked for, but takes it later. */
class FakeHistory {
  entries: unknown[] = [null, null];
  at = 1; // the entry before it is another page
  onpop = () => {};
  get state(): any {
    return this.entries[this.at];
  }
  pushState(state: unknown) {
    this.entries = [...this.entries.slice(0, this.at + 1), state];
    this.at++;
  }
  replaceState(state: unknown) {
    this.entries[this.at] = state;
  }
  back() {
    this.go(-1);
  }
  go(by: number) {
    const to = this.at + by;
    setTimeout(() => {
      this.at = to;
      this.onpop();
    });
  }
}

let page: FakeHistory;
let back: typeof import("./back");
const settle = () => new Promise(done => setTimeout(done, 5));

beforeEach(async () => {
  page = new FakeHistory();
  vi.stubGlobal("history", page);
  vi.stubGlobal("location", { pathname: "/" });
  vi.stubGlobal("document", { activeElement: null });
  vi.stubGlobal("HTMLElement", class {});
  vi.stubGlobal("addEventListener", (_: string, listener: () => void) => (page.onpop = listener));
  vi.resetModules();
  back = await import("./back");
});

test("one that opens as another closes doesn't leave the page when it closes too", async () => {
  const [setup, whimsy] = [{ close: vi.fn() }, { close: vi.fn() }];
  back.entered(setup);
  back.left(setup);
  back.entered(whimsy);
  await settle();
  expect(page.state).toEqual({ layer: 1 });
  back.left(whimsy);
  await settle();
  expect(page.at).toBe(1);
  expect(whimsy.close).not.toHaveBeenCalled();
});

test("Back closes what's on top, also when that opened as another closed", async () => {
  const [under, first, second] = [{ close: vi.fn() }, { close: vi.fn() }, { close: vi.fn() }];
  back.entered(under);
  back.entered(first);
  back.left(first);
  back.entered(second);
  await settle();
  page.back();
  await settle();
  expect([second.close.mock.calls.length, under.close.mock.calls.length]).toEqual([1, 0]);
  page.back();
  await settle();
  expect([under.close.mock.calls.length, page.at]).toEqual([1, 1]);
});

test("several that close at once take one step", async () => {
  const [group, inner, project] = [{ close: vi.fn() }, { close: vi.fn() }, { close: vi.fn() }];
  for (const layer of [group, inner, project]) back.entered(layer);
  back.left(project, inner);
  await settle();
  expect([page.at, page.state]).toEqual([2, { layer: 1 }]);
  page.back();
  await settle();
  expect([group.close, inner.close, project.close].map(close => close.mock.calls.length)).toEqual([1, 0, 0]);
});

test("Forward doesn't close what's still open", async () => {
  const [group, project] = [{ close: vi.fn() }, { close: vi.fn() }];
  back.entered(group);
  back.entered(project);
  page.back();
  await settle();
  page.go(1);
  await settle();
  await settle();
  expect([group.close.mock.calls.length, page.at]).toEqual([0, 2]);
});

test("one that closes while another is closing takes its entry along", async () => {
  const [group, project] = [{ close: vi.fn() }, { close: vi.fn() }];
  back.entered(group);
  back.entered(project);
  back.left(project);
  back.left(group);
  await settle();
  await settle();
  expect([page.at, page.state]).toEqual([1, null]);
});
