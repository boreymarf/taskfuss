<script setup lang="ts">
import {
  DialogClose,
  DialogContent,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
} from 'reka-ui'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()

const props = withDefaults(
  defineProps<{
    title?: string

    show_close?: boolean
    close_preset?:
      | 'close'
      | 'cancel'
      | 'ok'
      | 'no'
      | 'yes'
      | 'submit'
      | 'create'
      | 'save'
      | 'update'
      | 'delete'
      | 'confirm'
      | 'apply'
      | 'custom'
    close_custom?: string

    show_submit?: boolean
    submit_preset?:
      | 'ok'
      | 'submit'
      | 'create'
      | 'save'
      | 'update'
      | 'delete'
      | 'confirm'
      | 'apply'
      | 'yes'
      | 'no'
      | 'cancel'
      | 'close'
      | 'custom'
    submit_custom?: string
  }>(),
  {
    show_close: true,
    close_preset: 'close',
    show_submit: false,
    submit_preset: 'ok',
  }
)

const emit = defineEmits<{
  submit: []
}>()

const model = defineModel<boolean>({ default: false })

function resolvePreset(
  preset: string | undefined,
  custom: string | undefined,
  fallback: string
) {
  const p = preset ?? fallback
  if (p === 'custom') return custom ?? ''
  const key = `base.modal.${p}`
  return t(key)
}

const submitText = computed(() =>
  resolvePreset(props.submit_preset, props.submit_custom, 'ok')
)

const closeText = computed(() =>
  resolvePreset(props.close_preset, props.close_custom, 'close')
)
</script>

<template>
  <DialogRoot v-model:open="model">
    <DialogPortal>
      <DialogOverlay class="fixed inset-0 z-50 bg-black/60 backdrop-blur-sm" />
      <DialogContent class="fixed inset-0 z-50 flex items-center justify-center p-4 pointer-events-none outline-none">
        <div class="pointer-events-auto w-full max-w-md bg-white p-4 shadow-xl">
          <DialogTitle as="h1">{{ title ?? t('base.modal.title') }}</DialogTitle>
          <slot />
          <div class="mt-4 flex gap-2 justify-between">
            <DialogClose v-if="show_close" class="p-2">
              {{ closeText }}
            </DialogClose>
            <button v-if="props.show_submit" type="button" class="p-2" @click="emit('submit')">
              {{ submitText }}
            </button>
          </div>
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>