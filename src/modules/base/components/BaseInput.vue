<script setup lang="ts">
interface Props {
  type?: string;
}

withDefaults(defineProps<Props>(), {
  type: 'text',
});

const model = defineModel<string | number>();
</script>

<template>
  <input :type="type" v-bind="$attrs" v-model="model" class="h-8 bg-light-gray" />
</template>

<style scoped lang="scss">
input {
  width: 100%;
  box-sizing: border-box;
}
</style>