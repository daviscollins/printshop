// The cart leaves like a hot rod: the wheels spin in place, it rears up in its own smoke, and it's gone.

/** The wheels spin in place this long, or only for a moment if the cart is already moving. */
const SPIN = 230;
const SHORT_SPIN = 80;
const PEEL_OFF = 290;
const ARRIVE = 780;
const WHEEL = 13; // its radius, in Caster.svelte

export interface Puff {
  x: number;
  y: number;
  size: number;
  dx: number;
  dy: number;
  delay: number;
}

const wheelsOf = (cart: HTMLElement) => [...cart.querySelectorAll<SVGGElement>(".wheel")];
const sidewaysOf = (cart: HTMLElement) => parseFloat(getComputedStyle(cart).translate) || 0;
/** Tips the cart by about as much whether it's wide or narrow. */
const tilt = (cart: HTMLElement, lift: number) => Math.min(4, (Math.atan(lift / cart.offsetWidth) * 180) / Math.PI);

/** `by` is 1 when the cart leaves to the left, and -1 to the right. */
export function peelOut(cart: HTMLElement, by: number) {
  const from = sidewaysOf(cart); // it may still be rolling in, or a finger pushed it
  const spin = Math.abs(from) > 2 ? SHORT_SPIN : SPIN;
  const duration = spin + PEEL_OFF;
  const end = -innerWidth * by;
  const up = tilt(cart, 34) * by;
  const at = (part: number) => (spin * part) / duration;
  // It rears up on the back wheels
  cart.style.transformOrigin = by > 0 ? "100% 100%" : "0 100%";
  const rollOff = cart.animate(
    [
      { translate: `${from}px 0`, rotate: "0deg", easing: "ease-out" },
      { translate: `${from + 7 * by}px 1px`, rotate: `${up * 0.35}deg`, offset: at(0.3) },
      { translate: `${from + 4 * by}px -1px`, rotate: `${up * 0.5}deg`, offset: at(0.5) },
      { translate: `${from + 9 * by}px 1px`, rotate: `${up * 0.75}deg`, offset: at(0.7) },
      { translate: `${from + 6 * by}px -1px`, rotate: `${up * 0.9}deg`, offset: at(0.85) },
      { translate: `${from + 10 * by}px 0`, rotate: `${up}deg`, offset: at(1), easing: "cubic-bezier(.5,0,.9,.6)" },
      { translate: `${end}px 0`, rotate: `${up * 0.7}deg` },
    ],
    { duration, fill: "forwards" },
  );
  const wheels = wheelsOf(cart).map(wheel =>
    wheel.animate({ rotate: ["0turn", `${-5 * by}turn`] }, { duration, easing: "cubic-bezier(.3,.3,.7,.8)" }),
  );
  return [rollOff, ...wheels];
}

/** The next one comes in fast, brakes a little late and rocks back. */
export function skidIn(cart: HTMLElement, by: number) {
  const start = innerWidth * by;
  const dive = -tilt(cart, 9) * by;
  cart.style.transformOrigin = by > 0 ? "0 100%" : "100% 100%"; // onto the front wheels
  const rollIn = cart.animate(
    [
      { translate: `${start}px 0`, rotate: "0deg", easing: "cubic-bezier(.16,.8,.35,1)" },
      { translate: `${-12 * by}px 0`, rotate: `${dive}deg`, offset: 0.66, easing: "ease-in-out" },
      { translate: "0px 0", rotate: "0deg" },
    ],
    { duration: ARRIVE },
  );
  const wheels = wheelsOf(cart).map(wheel =>
    wheel.animate(
      [
        { rotate: `${start / WHEEL}rad`, easing: "cubic-bezier(.16,.8,.35,1)" },
        { rotate: `${(-12 * by) / WHEEL}rad`, offset: 0.66, easing: "ease-in-out" },
        { rotate: "0rad" },
      ],
      { duration: ARRIVE },
    ),
  );
  return [rollIn, ...wheels];
}

/** A cloud behind the back wheel, which does the work, and a little from the others before they lift off. */
export function smokeOf(cart: HTMLElement, frame: HTMLElement, by: number): Puff[] {
  const box = frame.getBoundingClientRect();
  const wheels = wheelsOf(cart);
  const back = by > 0 ? wheels.length - 1 : 0;
  return wheels.flatMap((wheel, n) => {
    const tire = wheel.getBoundingClientRect();
    const big = n === back;
    return Array.from({ length: big ? 14 : 3 }, (_, i) => ({
      x: tire.x + tire.width / 2 - box.x + by * 4,
      y: tire.bottom - box.y - 8,
      size: big ? 34 + Math.random() * 34 : 20 + Math.random() * 12,
      dx: by * (big ? -45 + Math.random() * 110 : 10 + Math.random() * 30),
      dy: -(big ? 4 + Math.random() * 80 : Math.random() * 16),
      delay: i * (big ? 22 : 40),
    }));
  });
}
