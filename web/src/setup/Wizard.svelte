<script lang="ts">
  // Setting up a printer: which one, how to reach it, the Bambu account if nobody is signed in to it, then the hours
  // it has already printed if it's new here. Every step can be skipped, and running it again starts from what's saved.
  import { tick } from "svelte";
  import { post } from "../lib/api";
  import { dialog } from "../lib/dialog.svelte";
  import ErrorLine from "../lib/ErrorLine.svelte";
  import { ALL_AMS, amsOf, asksAms, isBetaAms, keptAms, modelOf, MODELS } from "../lib/models";
  import { Saver } from "../lib/save.svelte";
  import { toast } from "../lib/toast.svelte";
  import { sums } from "../lib/sum-box";
  import { load, shop } from "../store.svelte";
  import type { ModelId, SetupPrinter, SetupView } from "../types";
  import { asksHours, foundSoFar } from "./asking";
  import { saveHours } from "./hours";

  let {
    setup,
    printer = "new",
    only,
  }: {
    setup: SetupView;
    /** The id of the one to change, or "new" to add one. */
    printer?: string;
    /** Only the Bambu account, for changing the sign-in. */
    only?: "bambu";
  } = $props();
  // svelte-ignore state_referenced_locally
  let id = printer;
  // svelte-ignore state_referenced_locally
  const saved: SetupPrinter = setup.printers.find(p => p.id === printer) ?? {
    id,
    name: "",
    model: "",
    ams: "",
    connection: null,
  };
  // svelte-ignore state_referenced_locally
  const another = id === "new" && !!setup.printers.length;
  /** What the page is made to look good with. More can be added all the same. */
  const PLENTY = 5;
  // svelte-ignore state_referenced_locally
  const tooMany = id === "new" && setup.printers.length >= PLENTY;
  const offered = MODELS.filter(m => m.offered);
  /** "P2S and P1S", however many there are. */
  const names = offered
    .map(m => m.name)
    .join(", ")
    .replace(/, (?=[^,]*$)/, " and ");

  // svelte-ignore state_referenced_locally
  let step = $state<"many" | "model" | "printer" | "bambu" | "hours">(only ?? (tooMany ? "many" : "model"));
  let model = $state<ModelId | "">(saved.model || (offered.length === 1 ? offered[0].id : ""));
  // What was picked before, or else what the printer reports or is listed as set up
  // svelte-ignore state_referenced_locally
  const here = id === shop.data?.desk || !setup.printers.length ? shop.data : null;
  const listed = here?.parts.find(p => p.kind === "gear" && p.on && ALL_AMS.includes(p.name))?.name;
  let ams = $state(saved.ams || here?.printer.units?.[0]?.model || listed || "");
  let name = $state(saved.name);
  let ip = $state(saved.connection?.ip ?? "");
  let serial = $state(saved.connection?.serial ?? "");
  let code = $state("");
  let email = $state("");
  let emailed = $state("");
  let asked = $state(false);
  let hours = $state("");
  // svelte-ignore state_referenced_locally
  const signedIn = setup.signed_in;
  /** The model the serial number turned out to be, when it isn't the one picked. */
  let mismatch = $state<ModelId>();
  let busy = $state(false);
  let heading = $state<HTMLElement>();
  const saver = new Saver();
  const help = $derived(modelOf(model)?.help);
  const units = $derived(amsOf(model));
  const picksAms = $derived(asksAms(model));
  // A choice the picked printer can't take isn't one
  $effect(() => {
    if (ams) ams = keptAms(ams, model);
  });
  const hasCode = $derived(!!saved.connection?.has_code && (!saved.model || model === saved.model));

  // svelte-ignore state_referenced_locally
  const TITLES = {
    many: "Add another printer?",
    model: another
      ? "Which printer are you adding?"
      : setup.printers.length > 1
        ? `Change ${saved.name}`
        : "Which printer do you have?",
    printer: "Connect your printer",
    bambu: "Your Bambu account",
    hours: "Has it printed before?",
  };

  /** Changes the step, and tells a screen reader what's on it. */
  async function go(to: typeof step) {
    step = to;
    saver.error = "";
    mismatch = undefined;
    await tick();
    heading?.focus();
    if (dialog.element) dialog.element.scrollTop = 0;
  }

  async function run(change: () => Promise<void>) {
    busy = true;
    await saver.run(change);
    busy = false;
  }

  /** After the printer comes the account, unless that's done. */
  const afterPrinter = () => (signedIn ? afterAccount() : go("bambu"));

  const desk = () => shop.sent?.printers.find(p => p.id === id);

  /** Last come the hours it had before, if it was added just now. */
  const afterAccount = () => (!only && asksHours(saved.model, desk()) ? go("hours") : dialog.close());

  function keepHours(e: SubmitEvent) {
    e.preventDefault();
    const printer = desk();
    if (printer) saveHours(printer, hours, saver, dialog.close);
  }

  interface Reply {
    printer: string;
    connected?: boolean;
    problem?: string;
    mismatch?: ModelId;
  }
  const send = async (connection: object) => {
    const reply = await post<Reply>("/api/setup/printer", {
      printer: id,
      model,
      ams: picksAms ? ams : "",
      ...connection,
    });
    // From here on it's changed and not added again, and its desk is the one behind this. The id can change once more,
    // when it was taken to be a printer that was removed and its serial number says it's another.
    if (id !== reply.printer) shop.sitAt((id = reply.printer));
    await load();
    return reply;
  };

  function pick(e: SubmitEvent) {
    e.preventDefault();
    run(async () => {
      // The saved connection is the other printer's
      const other = !!saved.model && model !== saved.model;
      ip = other ? "" : (saved.connection?.ip ?? "");
      serial = other ? "" : (saved.connection?.serial ?? "");
      await send({});
      if (name !== saved.name) {
        await post("/api/setup/printer/name", { printer: id, name });
        await load();
      }
      await go("printer");
    });
  }

  function connect(e: SubmitEvent) {
    e.preventDefault();
    run(async () => {
      mismatch = undefined;
      const reply = await send({ ip, serial, code });
      if (reply.mismatch) {
        // The server has saved the one it found
        model = reply.mismatch;
        // Back to the first step if the AMS picked doesn't go with what was found
        if (asksAms(model) && !amsOf(model).includes(ams)) await go("model");
        mismatch = reply.mismatch;
      } else if (!reply.connected) throw new Error(reply.problem);
      else {
        toast("Printer connected");
        code = "";
        await afterPrinter();
      }
    });
  }

  function bambu(e: SubmitEvent) {
    e.preventDefault();
    run(async () => {
      if (!asked) {
        await post("/api/setup/bambu/code", { email });
        asked = true;
        saver.error = "";
        return;
      }
      const { spools } = await post<{ spools: number | null }>("/api/setup/bambu/login", { email, code: emailed });
      await load();
      await afterAccount();
      toast(spools === null ? "Signed in" : `Signed in. Found ${spools} ${spools === 1 ? "spool" : "spools"}.`);
    });
  }
</script>

<div class="dh">
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <h2 id="dt" tabindex="-1" autofocus bind:this={heading}>{TITLES[step]}</h2>
    <div class="muted">
      {#if step === "many"}printshop is designed for up to {PLENTY} printers, and you have {setup.printers.length}.
      {:else if step === "model"}printshop supports the {names}.
      {:else if step === "printer"}printshop only reads from it, over your home network.
      {:else if step === "hours"}{foundSoFar(desk(), shop.data?.cloud)}
      {:else}Optional. It brings in your filament library and past prints.{/if}
    </div>
  </div>
</div>

{#if step === "many"}
  <div class="setup">
    <p>You can add more, but the page may not look its best.</p>
    <div class="acts">
      <span class="sp"></span>
      <button type="button" class="btn quiet" onclick={dialog.close}>Cancel</button>
      <button type="button" class="btn go" onclick={() => go("model")}>Add anyway</button>
    </div>
  </div>
{:else if step === "model"}
  <form class="setup" onsubmit={pick}>
    {#if saved.name}
      <label>Name<input bind:value={name} required maxlength="30" autocomplete="off" /></label>
    {/if}
    <div class="seg2 pairs" role="radiogroup" aria-label="Printer">
      {#each offered as m (m.id)}<label>
          <input type="radio" name="model" value={m.id} bind:group={model} required />Bambu Lab {m.name}{#if m.beta}<span
              class="beta"
            >
              Beta
            </span>{/if}
        </label>{/each}
    </div>
    {#if picksAms}
      <h3>Which AMS do you have?</h3>
      <div class="seg2 pairs" role="radiogroup" aria-label="AMS">
        {#each units as unit (unit)}<label>
            <input type="radio" name="ams" value={unit} bind:group={ams} required />{unit}{#if isBetaAms(unit)}<span
                class="beta"
              >
                Beta
              </span>{/if}
          </label>{/each}
      </div>
      <p>printshop follows what's loaded through the AMS, so it needs one.</p>
      {#if modelOf(model)?.amsNote}<p>{modelOf(model)?.amsNote}</p>{/if}
    {:else}
      <p>printshop finds the {modelOf(model)?.name}'s own AMS by itself, and any others you connect to it.</p>
    {/if}
    {#if mismatch}
      <p class="err" role="alert">That serial number belongs to the {modelOf(mismatch)?.name}. Pick the AMS it has.</p>
    {/if}
    <ErrorLine {saver} />
    <div class="acts">
      <span class="sp"></span>
      <button type="button" class="btn quiet" onclick={dialog.close}>Skip for now</button>
      <button class="btn go" disabled={busy || !model || (picksAms && !ams)}>Next</button>
    </div>
  </form>
{:else if step === "printer"}
  <form class="setup" onsubmit={connect}>
    <label>
      IP address<input bind:value={ip} required inputmode="decimal" autocomplete="off" placeholder="192.168.1.20" />
      <small>{help?.ip}</small>
    </label>
    <label>
      Serial number<input bind:value={serial} required autocomplete="off" autocapitalize="characters" />
      <small>{help?.serial}</small>
    </label>
    <label>
      Access code<input
        type="password"
        bind:value={code}
        required={!hasCode}
        autocomplete="off"
        placeholder={hasCode ? "Saved. Leave empty to keep it." : ""}
      />
      <small>{help?.code}</small>
    </label>
    {#if setup.hint}<p class="hint">{setup.hint}</p>{/if}
    {#if mismatch}
      <p class="err" role="alert">
        That serial number belongs to the {modelOf(mismatch)?.name}, so your printer is set to that. Press Connect.
      </p>
    {/if}
    <ErrorLine {saver} />
    {#if saver.error}<p class="muted">
        If it keeps failing, check that OrbStack is allowed under Local Network in the Mac's privacy settings.
      </p>{/if}
    <div class="acts">
      <button type="button" class="btn" onclick={() => go("model")}>Back</button>
      <span class="sp"></span>
      <button type="button" class="btn quiet" onclick={afterPrinter}>Skip</button>
      <button class="btn go" disabled={busy}>{busy ? "Connecting…" : "Connect"}</button>
    </div>
  </form>
{:else if step === "hours"}
  <form class="setup" onsubmit={keepHours}>
    <label>
      Hours on its screen<input bind:value={hours} {@attach sums} required inputmode="decimal" autocomplete="off" />
      <small>{help?.hours}</small>
    </label>
    <ErrorLine {saver} />
    <div class="acts">
      <span class="sp"></span>
      <button type="button" class="btn quiet" onclick={dialog.close}>Skip</button>
      <button class="btn go">Save</button>
    </div>
  </form>
{:else}
  <form class="setup" onsubmit={bambu}>
    {#if signedIn}<p>You're signed in. To use another account, sign in again here.</p>{/if}
    <label>
      Email address<input type="email" bind:value={email} required autocomplete="email" disabled={asked} />
      <small>Bambu emails a code to it, so there's no password to enter.</small>
    </label>
    {#if asked}<label>
        Code from the email<input bind:value={emailed} required inputmode="numeric" autocomplete="one-time-code" />
      </label>{/if}
    <ErrorLine {saver} />
    <div class="acts">
      {#if asked || !only}
        <button type="button" class="btn" onclick={() => (asked ? (asked = false) : go("printer"))}>Back</button>
      {/if}
      <span class="sp"></span>
      <button type="button" class={["btn", signedIn && !asked ? "go" : "quiet"]} onclick={afterAccount}>
        {signedIn ? "Done" : "Skip"}
      </button>
      <button class={["btn", { go: !signedIn || asked }]} disabled={busy}>
        {asked ? "Sign in" : "Email me a code"}
      </button>
    </div>
  </form>
{/if}

<style>
  /* in columns, so the printers and the AMS units line up */
  .pairs {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(236px, 100%), 1fr));
  }

  /* One column, with everything on the heading's left edge */
  .setup {
    display: grid;
    gap: 14px;
    padding: 0 24px 22px;
  }
  .setup label:not(.seg2 label) {
    display: grid;
    gap: 5px;
    font-weight: 600;
  }
  .setup input:not([type="radio"]) {
    width: 100%;
    box-sizing: border-box;
    font: inherit;
    font-weight: 400;
    padding: 8px 10px;
    border: 1px solid #5a677a66;
    border-radius: 9px;
    background: #fff;
    color: inherit;
  }
  .beta {
    border: 1px solid currentColor;
    border-radius: 99px;
    padding: 0 6px;
    font-size: 11px;
    line-height: 16px;
    opacity: 0.75;
  }
  h3 {
    margin: 4px 0 -4px;
    font-size: inherit;
  }
  small,
  p {
    margin: 0;
    font-weight: 400;
    color: var(--ink2);
  }
  small {
    font-size: 13px;
  }
  .hint {
    font-size: 13px;
    padding: 10px 12px;
    border: 1px dashed #5a677a66;
    border-radius: 9px;
    overflow-wrap: anywhere;
  }
  .setup .acts {
    padding: 0;
    margin: 4px 0 0;
  }
  /* The error line takes no room until there's something to say */
  .setup :global(.err:empty) {
    display: none;
  }
</style>
