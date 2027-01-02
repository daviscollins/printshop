// Lets a number box take a sum, such as 820-45, and shows what it comes to once the box is left.
// It stays the box it is until a sign is typed: a browser's number box can't hold one, so it's a text box for just that
// long. Only on a computer, since a phone's number keys have no signs.
import type { Attachment } from "svelte/attachments";
import { signOf, workOut } from "./sums";

const COMMA = (1.5).toLocaleString().includes(",");
const WRONG = "This can't be worked out.";

export const sums: Attachment<HTMLInputElement> = box => {
  const type = box.type;
  /** What the box held when it was entered. */
  let before = "";
  let summing = false;
  /** The result was passed on already, so the browser doesn't need to say again that the box changed. */
  let told = false;
  /** The browser can think the box was left while its type changes. */
  let switching = false;

  function be(kind: string, value: string) {
    switching = true;
    box.type = kind;
    box.value = value;
    switching = false;
  }
  function mark(wrong: string) {
    box.setCustomValidity(wrong);
    box.title = wrong;
    if (wrong) box.setAttribute("aria-invalid", "true");
    else box.removeAttribute("aria-invalid");
  }

  function begin(text: string) {
    summing = true;
    be("text", text);
    box.setSelectionRange(text.length, text.length);
    box.form?.addEventListener("submit", onsubmit, true);
    retype();
  }
  function end() {
    summing = false;
    box.form?.removeEventListener("submit", onsubmit, true);
  }
  /** What's typed isn't the box's value until it's worked out, but the card around it has to know there's something. */
  const retype = () => box.parentElement?.dispatchEvent(new Event("input", { bubbles: true }));

  /** Shows the result and passes it on. A sum that's wrong, or comes to what the box doesn't take, stays as it was typed. */
  function finish() {
    if (!summing || switching) return true;
    const typed = box.value;
    const result = typed.trim() ? workOut(typed, before, COMMA) : "";
    let wrong = result === null ? WRONG : "";
    if (result !== null) {
      box.setCustomValidity("");
      be(type, String(result));
      if (result !== "" && !box.validity.valid) wrong = box.validationMessage;
      else if (Number(result) < 0) wrong = WRONG;
    }
    if (wrong) {
      be("text", typed);
      mark(wrong);
      return false;
    }
    mark("");
    end();
    told = false;
    for (const name of ["input", "change"]) box.dispatchEvent(new Event(name, { bubbles: true }));
    told = true;
    before = box.value;
    return true;
  }

  function onsubmit(e: Event) {
    if (finish()) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    box.reportValidity();
  }
  function onfocus() {
    if (!switching && !summing) before = box.value;
  }
  const onPhone = () => matchMedia("(pointer: coarse)").matches;
  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Enter") finish();
    // An empty box has nothing to count on from
    if (summing || type !== "number" || !signOf(e.key) || e.metaKey || e.ctrlKey || !box.value || box.readOnly) return;
    if (onPhone()) return;
    e.preventDefault();
    begin(box.value + e.key);
  }
  function onpaste(e: ClipboardEvent) {
    const text = e.clipboardData?.getData("text").trim() ?? "";
    if (summing || type !== "number" || !/^[-+]?[\d.,\s]+[-+*/x×÷−]|^[-+]\s*[\d.]/i.test(text)) return;
    if (onPhone()) return;
    e.preventDefault();
    begin(/^[-+]/.test(text) ? box.value + text : text);
  }
  function oninput(e: Event) {
    if (!e.isTrusted) return;
    told = false;
    if (!summing) {
      // A box for text can hold the sign already
      if (type !== "text" || ![...box.value].some(signOf) || onPhone()) return;
      summing = true;
      box.form?.addEventListener("submit", onsubmit, true);
    }
    e.stopImmediatePropagation();
    mark("");
    retype();
  }
  function onchange(e: Event) {
    if (!e.isTrusted || (!summing && !told)) return;
    e.stopImmediatePropagation();
    finish();
  }

  const stop = new AbortController();
  const first = { capture: true, signal: stop.signal }; // ahead of whatever else listens to the box
  box.addEventListener("focus", onfocus, first);
  box.addEventListener("keydown", onkeydown, first);
  box.addEventListener("paste", onpaste, first);
  box.addEventListener("input", oninput, first);
  box.addEventListener("change", onchange, first);
  box.addEventListener("blur", finish, first);
  return () => {
    end();
    stop.abort();
  };
};
