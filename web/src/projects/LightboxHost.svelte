<script lang="ts">
  import { fileUrl } from "../lib/api";
  import { stem } from "../lib/format";
  import { lightbox } from "./lightbox.svelte";
  import LightboxPhoto from "./LightboxPhoto.svelte";
  import LightboxVideo from "./LightboxVideo.svelte";
  import { isVideo } from "./projects";

  const DEFAULT_RATIO = 4 / 3;
  const file = $derived(lightbox.files[lightbox.at]);
  let ratio = $state(DEFAULT_RATIO);
  const onsize = (width: number, height: number) => {
    if (width && height) ratio = width / height;
  };

  const inVideo = (e: Event) => e.target instanceof HTMLVideoElement; // it has its own controls

  function onkeydown(e: KeyboardEvent) {
    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!by || inVideo(e)) return;
    e.preventDefault();
    lightbox.step(by);
  }

  let touch: Touch | null = null;
  const ontouchstart = (e: TouchEvent) => (touch = e.touches.length === 1 && !inVideo(e) ? e.touches[0] : null);
  function ontouchend(e: TouchEvent) {
    const start = touch;
    const zoomedIn = (visualViewport?.scale ?? 1) > 1.05;
    touch = null;
    if (!start || zoomedIn) return;
    const x = e.changedTouches[0].clientX - start.clientX;
    const y = e.changedTouches[0].clientY - start.clientY;
    if (Math.abs(x) > 50 && Math.abs(x) > 2 * Math.abs(y)) lightbox.step(x < 0 ? 1 : -1);
  }

  function onclose() {
    lightbox.closed();
    if (!lightbox.files.length) ratio = DEFAULT_RATIO;
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
<dialog
  id="look"
  aria-label="Photos and videos"
  style:--r={ratio.toFixed(4)}
  bind:this={lightbox.element}
  onclick={e => e.target === e.currentTarget && lightbox.close()}
  {onkeydown}
  {ontouchstart}
  {ontouchend}
  {onclose}
>
  {#if file}
    <figure>
      <div class="lkpic">
        {#key file.path}{#if isVideo(file.name)}<LightboxVideo {file} {onsize} />{:else}<LightboxPhoto
              {file}
              {onsize}
            />{/if}{/key}
      </div>
      <figcaption>{stem(file.name)}</figcaption>
    </figure>
    <div class="lkbar">
      {#if lightbox.files.length > 1}
        <button class="btn" data-go="-1" aria-label="Previous" onclick={() => lightbox.step(-1)}>‹</button>
        <span class="num">{lightbox.at + 1} of {lightbox.files.length}</span>
        <button class="btn" data-go="1" aria-label="Next" onclick={() => lightbox.step(1)}>›</button>
      {/if}
      <a class="btn" href={fileUrl(file.path)} download>Download</a>
      <button class="btn" onclick={lightbox.close}>Close</button>
    </div>
  {/if}
</dialog>
