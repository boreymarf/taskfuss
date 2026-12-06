<script setup lang="ts">
import { reactive, watch } from 'vue';
import type { Field_Serialize, FieldValueError } from '@generated/bindings';
import FieldRenderer from './FieldRenderer.vue';

const props = defineProps<{
  fields: Field_Serialize[];
  errors?: Record<string, FieldValueError>;
}>();

const model = defineModel<Record<string, unknown>>({ default: () => ({}) });

// 1) Dictionary: { [fieldId]: null } — seeded from any existing model values
const values = reactive<Record<string, unknown>>(
  Object.fromEntries(
    props.fields.map((f) => [f.id, model.value?.[f.id] ?? null]),
  ),
);

// Keep dictionary keys in sync if `fields` changes (ids added / removed)
watch(
  () => props.fields,
  (fields) => {
    const ids = new Set(fields.map((f) => f.id));
    for (const id of ids) {
      if (!(id in values)) values[id] = null;
    }
    for (const key of Object.keys(values)) {
      if (!ids.has(key)) delete values[key];
    }
  },
);

// 2) Push the whole dictionary up whenever any field updates
watch(
  values,
  (v) => {
    model.value = { ...v };
  },
  { deep: true },
);
</script>

<template>
  <div class="field-form">
    <FieldRenderer
      v-for="field in props.fields"
      :key="field.id"
      v-model="values[field.id]"
      :field="field"
      :error="props.errors?.[field.id]"
    />
  </div>
</template>

<style scoped lang="scss">
.field-form {
  display: flex;
  flex-direction: column;
  width: 100%;
  gap: 0.75rem;

  > * {
    width: 100%;
  }
}
</style>