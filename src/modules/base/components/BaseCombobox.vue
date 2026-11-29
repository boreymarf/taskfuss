<script setup lang="ts">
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

// Пример данных
const items = [
    { value: 'todo', label: 'Задача' },
    { value: 'in-progress', label: 'В процессе' },
    { value: 'done', label: 'Готово' },
]
</script>

<template>
    <ComboboxRoot>
        <ComboboxAnchor class="flex items-center w-full h-6">
            <ComboboxInput class="h-full w-full m-0 p-0" />

            <ComboboxTrigger class="sqr h-full shrink-0 flex items-center justify-center p-0">
                <IconChevronDown size="1em" />
            </ComboboxTrigger>

            <ComboboxCancel class="sqr h-full shrink-0 flex items-center justify-center p-0">
                <IconX size="1em" />
            </ComboboxCancel>
        </ComboboxAnchor>

        <ComboboxPortal>
            <ComboboxContent class="border-2 border-solid border-black bg-white" position="popper"
                positionStrategy="fixed" side="bottom" align="start" :side-offset="4">
                <ComboboxViewport class="combobox-viewport">
                    <ComboboxEmpty class="combobox-empty">Ничего не найдено</ComboboxEmpty>

                    <ComboboxItem v-for="item in items" :key="item.value" :value="item.value" class="combobox-item">
                        <ComboboxItemIndicator class="combobox-item-indicator" />
                        {{ item.label }}
                    </ComboboxItem>

                </ComboboxViewport>
            </ComboboxContent>
        </ComboboxPortal>
    </ComboboxRoot>
</template>

<style lang="scss"></style>
