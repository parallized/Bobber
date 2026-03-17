<script setup lang="ts">
import DeviceSelect from './components/device-select.vue';
import PeakGraph from './components/peak-graph.vue';
import Runtime from './components/runtime/index.vue';
import Titlebar from './components/titlebar.vue';
</script>

<template>
  <div class="w-full h-full">
    <Titlebar></Titlebar>
    <main class="px-5 py-4 flex h-full flex-col gap-4 items-start max-h-[520px]">
      <div class="flex w-full gap-3">
        <DeviceSelect></DeviceSelect>
      </div>
      <PeakGraph></PeakGraph>
      <Runtime></Runtime>
    </main>
  </div>
</template>

<style lang="scss"></style>
