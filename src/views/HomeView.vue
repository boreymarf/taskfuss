<script setup lang="ts">
import { commands } from '@/generated/bindings';
import BaseButton from '@/modules/base/components/BaseButton.vue';
import { onMounted, ref } from 'vue';

const stats = ref()

const getStats = async () => {
    stats.value = await commands.getSessionInfo();
}

onMounted(async () => {
    await getStats();
})

</script>

<template>
    <pre>{{ JSON.stringify(stats, null, 4) }}</pre>
    <BaseButton @click="getStats">Refresh</BaseButton>
</template>

<style lang="scss" scoped></style>
