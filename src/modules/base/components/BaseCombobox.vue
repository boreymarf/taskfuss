<!-- Docs for Reka-ui component: https://reka-ui.com/docs/components/combobox -->
<script setup lang="ts" generic="const T extends readonly ComboboxOption[]">
import { IconChevronDown, IconX } from '@tabler/icons-vue';
import {
    ComboboxAnchor,
    ComboboxCancel,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxItemIndicator,
    ComboboxPortal,
    ComboboxRoot,
    ComboboxTrigger,
    ComboboxViewport,
} from 'reka-ui'
import { computed } from 'vue';
import { ComboboxOption } from '../types/combobox';

const props = defineProps<{
    items: T
}>()
type Value = T[number]['value']
const model = defineModel<Value | null>()

const labelsByValue = computed(() =>
    new Map(props.items.map(i => [i.value, i.label]))
)

const displayValue = (value: Value | null) => {
    if (value == null) return ''
    return labelsByValue.value.get(value) ?? String(value)
}

</script>

<template>
    <ComboboxRoot v-model="model" reset-model-value-on-clear>
        <ComboboxAnchor class="flex w-full h-8">
            <ComboboxInput class="p-1 bg-light-gray combobox-input grow min-w-0 " :display-value="displayValue" />

            <ComboboxTrigger class="p-0 bg-light-gray shrink-0 aspect-square flex items-center justify-center">
                <IconChevronDown size="1em" />
            </ComboboxTrigger>

            <ComboboxCancel class="p-0 bg-light-gray shrink-0 aspect-square flex items-center justify-center">
                <IconX size="1em" />
            </ComboboxCancel>
        </ComboboxAnchor>

        <ComboboxPortal>
            <ComboboxContent
                class="z-100 border-1 border-solid border-black bg-white p-1 w-[var(--reka-combobox-trigger-width)]"
                position="popper" positionStrategy="fixed" side="bottom" align="start" :side-offset="4">
                <ComboboxViewport>
                    <ComboboxEmpty class="combobox-empty">{{ $t("base.combobox.not_found") }}</ComboboxEmpty>

                    <ComboboxItem v-for="item in items" :key="item.value" :value="item.value" class="combobox-item p-1">
                        <ComboboxItemIndicator />
                        {{ item.label }}
                    </ComboboxItem>
                </ComboboxViewport>
            </ComboboxContent>
        </ComboboxPortal>
    </ComboboxRoot>
</template>

<style lang="scss">

.combobox-empty {
    font-family: 'Inter Variable', sans-serif;
    font-size: 0.875rem;
}

.combobox-input {
    font-family: 'Inter Variable', sans-serif;
    font-size: 0.875rem;
}

.combobox-item {
    cursor: pointer;
    font-family: 'Inter Variable', sans-serif;
    font-size: 0.875rem;

    // Reka-ui uses [data-highlighted] to show selected item
    &:hover,
    &[data-highlighted] {
        background: theme('colors.light-gray');
    }
}
</style>