// Simple sums, such as "820-45".

const SIGNS: Record<string, string> = { "−": "-", "–": "-", x: "*", X: "*", "×": "*", "÷": "/" };
/** The sign a key types, or nothing for any other key. */
export const signOf = (key: string) => SIGNS[key] ?? (/^[-+*/]$/.test(key) ? key : "");

/**
 * What a sum comes to, rounded to two decimals, or null if it can't be worked out. One that starts with a plus or minus
 * counts on from `before`. `comma` says that decimals are written with one here.
 */
export function workOut(text: string, before = "", comma = false): number | null {
  let sum = [...text.replace(/\s/g, "")].map(c => signOf(c) || c).join("");
  if (/^[-+]/.test(sum)) sum = before.trim() + sum;
  if (comma) sum = sum.replaceAll(",", ".");
  if (!/^(\d+\.?\d*|\.\d+)([-+*/](\d+\.?\d*|\.\d+))*$/.test(sum)) return null;

  // Times and divide first, which leaves a list to add up
  const [first, ...steps] = sum.match(/^[\d.]+|[-+*/][\d.]+/g)!;
  const terms = [Number(first)];
  for (const step of steps) {
    const number = Number(step.slice(1));
    if (step[0] === "*") terms.push(terms.pop()! * number);
    else if (step[0] === "/") terms.push(terms.pop()! / number);
    else terms.push(step[0] === "-" ? -number : number);
  }
  const total = terms.reduce((a, b) => a + b);
  return Number.isFinite(total) ? Number(total.toFixed(2)) + 0 : null;
}
