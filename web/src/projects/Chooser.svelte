<script lang="ts">
  // Chooses one of very many by typing part of its name
  import { matching, type Choice } from "./choose";

  interface Props {
    /** What it's for, also shown while it's empty. */
    label: string;
    /** The same for a screen reader, with what it's about. */
    about: string;
    choices: Choice[];
    onchoose: (id: string) => void;
    /** What's always offered last. */
    other: string;
    onother: () => void;
  }
  let { label, about, choices, onchoose, other, onother }: Props = $props();
  const uid = $props.id();
  let input: HTMLInputElement;
  let typed = $state("");
  let open = $state(false);
  /** Which line Enter takes. The one after the last that was found is `other`. */
  let at = $state(0);
  const found = $derived(open ? matching(choices, typed) : []);
  const active = $derived(Math.min(at, found.length));

  function close() {
    open = false;
    typed = "";
    at = 0;
  }
  function take(i: number) {
    const choice = found[i];
    close();
    input.blur();
    if (choice) onchoose(choice.id);
    else onother();
  }
  function show() {
    open = true;
    // On a phone, leave room for the list above the keyboard
    if (matchMedia("(pointer: coarse)").matches) setTimeout(() => input.scrollIntoView({ block: "start" }), 250);
  }
  function onkeydown(e: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step) {
      const count = found.length + 1;
      if (open) at = (active + step + count) % count;
      else show();
    } else if (e.key === "Enter" && open) take(active);
    else if (e.key === "Escape" && open) close();
    else return;
    e.preventDefault();
  }
</script>

<div class="chooser">
  <input
    bind:this={input}
    role="combobox"
    aria-label={about}
    aria-expanded={open}
    aria-controls="{uid}-list"
    aria-autocomplete="list"
    aria-activedescendant={open ? `${uid}-${active}` : undefined}
    autocomplete="off"
    spellcheck="false"
    placeholder={label}
    bind:value={typed}
    oninput={() => ((open = true), (at = 0))}
    onfocus={show}
    onclick={() => open || show()}
    onblur={close}
    {onkeydown}
  />
  {#if open}
    <!-- the text field keeps the focus, or the list would be gone before the click -->
    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <div class="found" id="{uid}-list" role="listbox" aria-label={label} onpointerdown={e => e.preventDefault()}>
      {#snippet line(i: number, name: string, about = "")}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
        <div
          id="{uid}-{i}"
          role="option"
          class={{ other: i === found.length }}
          aria-selected={i === active}
          onpointermove={() => (at = i)}
          onclick={() => take(i)}
        >
          <b>{name}</b>{#if about}<small>{about}</small>{/if}
        </div>
      {/snippet}
      {#each found as c, i (c.id)}{@render line(i, c.name, c.about)}{/each}
      {@render line(found.length, other)}
    </div>
  {/if}
</div>
