// How tall the desk has to be for each printer. steady.svelte.ts measures them.

export interface Heights {
  width: number;
  of: Record<string, number>;
}

/** The height for all of `printers`, which is none for only one. */
export const tallest = ({ of }: Heights, printers: string[]) =>
  printers.length > 1 ? Math.max(0, ...printers.map(id => of[id] ?? 0)) : 0;

/** What's known after measuring one. At another width, the rest have to be measured again. */
export const measured = (known: Heights, width: number, printer: string, height: number): Heights =>
  known.width === width ? { width, of: { ...known.of, [printer]: height } } : { width, of: { [printer]: height } };
