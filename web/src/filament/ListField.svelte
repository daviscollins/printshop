<script lang="ts">
  // A dropdown of the usual answers, with one that opens a field to type another. A value the list doesn't have is
  // shown in that field as it is.
  interface Props {
    label: string;
    value: string;
    /** Names, or groups of them. */
    options: (string | { name: string; lines: string[] })[];
    /** What the choice that opens the field is called. */
    other: string;
    placeholder: string;
    required?: boolean;
    class?: string;
    onchange?: () => void;
  }
  let {
    label,
    value = $bindable(),
    options,
    other,
    placeholder,
    required,
    class: className,
    onchange,
  }: Props = $props();

  const names = $derived(options.flatMap(o => (typeof o === "string" ? o : o.lines)));
  /** The owner chose to type it, so the field stays even when what's typed is on the list. */
  let typing = $state(false);
  const custom = $derived(typing || (!!value && !names.includes(value)));
  const OTHER = "\0";
  const id = $props.id();

  function pick(choice: string) {
    typing = choice === OTHER;
    value = typing ? "" : choice;
    onchange?.();
  }
</script>

<div class={["listed", className]}>
  <label for={id}>{label}</label>
  <select
    {id}
    required={required && !custom}
    value={custom ? OTHER : value}
    onchange={e => pick(e.currentTarget.value)}
  >
    {#if !value && !custom}<option value="" disabled>Choose…</option>{/if}
    {#each options as o (typeof o === "string" ? o : o.name)}
      {#if typeof o === "string"}<option value={o}>{o}</option>
      {:else}<optgroup label={o.name}>
          {#each o.lines as line (line)}<option value={line}>{line}</option>{/each}
        </optgroup>{/if}
    {/each}
    <option value={OTHER}>{other}</option>
  </select>
  {#if custom}
    <input
      aria-label="{label}, typed"
      maxlength="60"
      {required}
      {placeholder}
      bind:value
      onfocus={() => (typing = true)}
      oninput={() => onchange?.()}
    />
  {/if}
</div>
