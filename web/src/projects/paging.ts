export const ROWS = 3;

/**
 * Which drawers are on a cart: three rows of however many columns fit.
 * `at` is any one on the cart, so the place is kept when the columns change. Past the end means the last cart.
 */
export function cartPage(total: number, cols: number, at: number, noun = "project") {
  const size = cols * ROWS;
  const pages = Math.max(1, Math.ceil(total / size));
  const page = Math.max(0, Math.min(Math.floor(at / size), pages - 1));
  const start = page * size;
  const end = Math.min(total, start + size);
  return {
    page,
    pages,
    size,
    start,
    end,
    label: `Page ${page + 1} of ${pages}`,
    range: `${start + 1}–${end} of ${total} ${noun}s`,
  };
}
