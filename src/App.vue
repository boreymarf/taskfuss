<script setup lang="ts">
import { RouterView } from 'vue-router'
import Sidebar from './modules/navigation/components/Sidebar.vue';

</script>

<template>
  <div class="h-screen flex">
    <Sidebar />
    <main class="grow border-l border-solid border-black p-4">
      <RouterView />
    </main>

  </div>

</template>