<script setup lang="ts">
import { AppError, commands, Field_Serialize, FieldValueError, Plan, Value } from '@/generated/bindings';
import BaseButton from '@/modules/base/components/BaseButton.vue';
import BaseCombobox from '@/modules/base/components/BaseCombobox.vue';
import { useDebounce } from '@/modules/base/composables/debounce';
import { ComboboxOption } from '@/modules/base/types/combobox';
import FieldForm from '@/modules/fields/components/FieldForm.vue';
import { extractSpectaError, unwrapAppError } from '@/utils/errors';
import { logger } from '@/utils/logger';
import { computed, onMounted, ref, watch } from 'vue';

type PlanSettingsFields = Field_Serialize[]

const emit = defineEmits<{
    cancel: []
    submit: []
}>()

const plans = ref<Plan[]>([]) // all plans
const selectedPlanId = ref<string | null>(null) // currently selected plan (or null)
const selectedPlanSettingsFields = ref<PlanSettingsFields | null>(null) // fields to show
const settingsValues = ref<Record<string, unknown>>({}) // all values collected
const validationError = ref<AppError | null>(null) // general error

const planOptions = computed<ComboboxOption[]>(() =>
    plans.value.map(p => ({ value: p.id, label: p.name }))
)

const fieldErrors = computed<Record<string, FieldValueError> | undefined>(() => {
    // If there's no error value
    const e = validationError.value
    if (!e) return undefined

    // If it's not the 'form' error
    const formError = unwrapAppError(e, "form")
    if (!formError) return undefined

    const entry = extractSpectaError(formError)
    return entry.tag === "Invalid" ? entry.payload : undefined
})
const validateSettingsForm = async () => {
    try {
        validationError.value = null
        await commands.validateSettingsForm(
            selectedPlanId.value!,
            settingsValues.value as Value,
        )
    } catch (e) {
        validationError.value = e as AppError
    }
}

const onCancel = () => {
    selectedPlanId.value = null
    selectedPlanSettingsFields.value = null
    settingsValues.value = {}
    validationError.value = null
    emit('cancel')
}

const onSubmit = async () => {
    if (!selectedPlanId.value) {
        logger.error("Somehow trying to submit new quest with no selected plan")
        return
    }

    await validateSettingsForm()

    if (validationError.value != null) {
        logger.error(`Cannot submit new quest with errors present ${JSON.stringify(validationError.value)}`)
        return
    }

    commands.createQuest(selectedPlanId.value, settingsValues.value as Value)
    emit('submit')
}

watch(selectedPlanId, async (id) => {
    if (id == null) {
        selectedPlanSettingsFields.value = null
        return
    }
    const result = await commands.getPlanSettingsFields(id)
    if (selectedPlanId.value === id) { // всё ещё актуально?
        selectedPlanSettingsFields.value = result
    }
}, { immediate: true })

const { debounced: debouncedValidate } = useDebounce(validateSettingsForm, 300)
watch(settingsValues, debouncedValidate, { deep: true })

/* Lifecycle */
onMounted(async () => {
    plans.value = await commands.getAllPlans()
})
</script>

<template>
    <div class="gap-4 flex flex-col">
        <BaseCombobox :items="planOptions" v-model="selectedPlanId" />
        <FieldForm v-if="selectedPlanSettingsFields" :fields="selectedPlanSettingsFields" v-model="settingsValues"
            :errors="fieldErrors" />
        <div class="justify-between flex">
            <BaseButton @click="onCancel">
                {{ $t("base.modal.cancel") }}
            </BaseButton>
            <BaseButton @click="onSubmit">
                {{ $t("base.modal.create") }}
            </BaseButton>
        </div>
    </div>
</template>

<style lang="css" scoped>
</style>