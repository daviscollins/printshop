// Dropping files onto something.
import type { Attachment } from "svelte/attachments";

const hasFiles = (e: DragEvent) => !!e.dataTransfer?.types.includes("Files");

/** Highlights an element while files are over it, and hands them over when they're dropped. */
export function dropZone(onfiles: (files: File[]) => void): Attachment<HTMLElement> {
  return el => {
    const over = (e: DragEvent) => {
      if (!hasFiles(e)) return;
      e.preventDefault();
      el.classList.add("dropping");
    };
    const leave = (e: DragEvent) => {
      if (!el.contains(e.relatedTarget as Node | null)) el.classList.remove("dropping");
    };
    const drop = (e: DragEvent) => {
      if (!hasFiles(e)) return;
      e.preventDefault();
      el.classList.remove("dropping");
      onfiles([...e.dataTransfer!.files]);
    };
    el.addEventListener("dragover", over);
    el.addEventListener("dragleave", leave);
    el.addEventListener("drop", drop);
    return () => {
      el.removeEventListener("dragover", over);
      el.removeEventListener("dragleave", leave);
      el.removeEventListener("drop", drop);
    };
  };
}

/** For the whole page: a file dropped next to a drop zone would otherwise replace the page. */
export function ignoreDrop(e: DragEvent) {
  if (!e.defaultPrevented && hasFiles(e)) e.preventDefault();
}
