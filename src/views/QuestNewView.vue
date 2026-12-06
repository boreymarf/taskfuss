<script setup lang="ts">
import { AppError, commands, Field_Serialize, FieldValueError, Plan } from '@/generated/bindings';
import BaseCombobox from '@/modules/base/components/BaseCombobox.vue';
import { useDebounce } from '@/modules/base/composables/debounce';
import { ComboboxOption } from '@/modules/base/types/combobox';
import FieldForm from '@/modules/fields/components/FieldForm.vue';
import { extractSpectaError, unwrapAppError } from '@/utils/errors';
import { computed, onMounted, ref, watch } from 'vue';

type PlanSettingsFields = Field_Serialize[]

const plans = ref<Plan[]>([]) // all plans
const selectedPlanId = ref<string | null>(null) // currently selected plan (or null)
const selectedPlanSettingsFields = ref<PlanSettingsFields | null>(null) // fields to show

const settings_values = ref<Record<string, unknown>>({}); // all values collected
const validation_error = ref<AppError | null>(null); // general error

const planOptions = computed<ComboboxOption[]>(() =>
    plans.value.map(p => ({ value: p.id, label: p.name }))
)

const field_errors = computed<Record<string, FieldValueError> | undefined>(() => {
    // If there's no error value
    const e = validation_error.value;
    if (!e) return undefined;

    // If it's not the 'form' error
    const formError = unwrapAppError(e, "form");
    if (!formError) return undefined;

    const entry = extractSpectaError(formError);
    return entry.tag === "Invalid" ? entry.payload : undefined;
});

onMounted(async () => {
  plans.value = await commands.getAllPlans()
})

watch(selectedPlanId, async (id) => {
    if (id == null) {
        selectedPlanSettingsFields.value = null
        return
    }
    const result = await commands.getPlanSettingsFields(id)
    if (selectedPlanId.value === id) {   // всё ещё актуально?
        selectedPlanSettingsFields.value = result
    }
}, { immediate: true })

async function validateSettingsForm() {
  try {
    validation_error.value = null;
    await commands.validateSettingsForm(selectedPlanId.value!, settings_values.value as any);
  } catch (e) {
    validation_error.value = e as AppError;
    console.error("validate_settings_form failed:", e);
  }
}

const { debounced: debouncedValidate } = useDebounce(validateSettingsForm, 300);

watch(settings_values, debouncedValidate, { deep: true });

</script>

<template>
    <div class="gap-4 flex flex-col">
        <p> {{ JSON.stringify(selectedPlanId) }} </p>
        <BaseCombobox :items="planOptions" v-model="selectedPlanId" />
        <FieldForm v-if="selectedPlanSettingsFields" :fields="selectedPlanSettingsFields" v-model="settings_values"
            :errors="field_errors" />
    </div>
</template>

<style lang="css" scoped>
</style>