<script lang="ts">
  // Mockup only: a group opened
  import CloseButton from "../lib/CloseButton.svelte";
  import type { Project } from "../types";
  import MockCart, { type Group } from "./MockCart.svelte";

  let { name, groups, projects, look }: { name: string; groups: Group[]; projects: Project[]; look: "a" | "b" } = $props();
</script>

<div class="ctop">
  <div class="ttl"><h2 id="dt" tabindex="-1">{name}</h2></div>
  <CloseButton />
</div>
<div class="inside">
  <div class="muted where"><button class="linkish">3D Prints</button><span>{projects.length} projects</span></div>
  <MockCart {groups} {projects} {look} tight opengroup={() => {}} />
  <div class="acts"><span class="sp"></span><button class="btn">New project in {name}</button></div>
</div>

<style>
  .ttl {
    margin-left: 0;
  }
  .inside {
    padding: 0 24px 22px;
  }
  .where {
    display: flex;
    gap: 14px;
  }
  .where button {
    padding: 0;
  }
  .acts {
    display: flex;
    margin-top: 14px;
  }
  .sp {
    flex: 1;
  }
</style>
