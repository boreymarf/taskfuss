<script setup lang="ts">
import { commands } from '@/generated/bindings';
import { onMounted, ref } from 'vue';

const stats = ref()

const getStats = async () => {
    stats.value = commands.getPlanRuntimeStats();
}

onMounted(async () => {
    await getStats();
})

</script>

<template>
 {{ JSON.stringify(stats, null, 4) }}
</template>

<style lang="scss" scoped>
</style>