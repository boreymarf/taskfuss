<script setup lang="ts">
import { IconCancel, IconChevronDown, IconX } from '@tabler/icons-vue';
import {
    ComboboxAnchor,
    ComboboxCancel,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxGroup,
    ComboboxInput,
    ComboboxItem,
    ComboboxItemIndicator,
    ComboboxLabel,
    ComboboxPortal,
    ComboboxRoot,
    ComboboxSeparator,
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
        <ComboboxAnchor class="flex items-center">
            <ComboboxInput class="" />
            <ComboboxTrigger class="sqr justify-center align-center p-1 flex">
                <IconChevronDown size="1em" />
            </ComboboxTrigger>
            <ComboboxCancel class="sqr justify-center align-center p-1 flex">
                <IconX size="1em" />
            </ComboboxCancel>
        </ComboboxAnchor>

        <ComboboxPortal>
            <ComboboxContent class="border-2 border-solid border-black bg-white" position="popper" positionStrategy="fixed"
                side="bottom" align="start" :side-offset="4">
                <ComboboxViewport class="combobox-viewport">
                    <ComboboxEmpty class="combobox-empty">Ничего не найдено</ComboboxEmpty>

                    <ComboboxItem v-for="item in items" :key="item.value" :value="item.value" class="combobox-item">
                        <ComboboxItemIndicator class="combobox-item-indicator" />
                        {{ item.label }}
                    </ComboboxItem>

                    <ComboboxSeparator class="combobox-separator" />

                    <ComboboxGroup class="combobox-group">
                        <ComboboxLabel class="combobox-label">Другое</ComboboxLabel>
                        <ComboboxItem class="combobox-item" :value="'other'">
                            <ComboboxItemIndicator class="combobox-item-indicator" />
                            Другое
                        </ComboboxItem>
                    </ComboboxGroup>
                </ComboboxViewport>
            </ComboboxContent>
        </ComboboxPortal>
    </ComboboxRoot>
</template>

<style lang="scss"></style>
