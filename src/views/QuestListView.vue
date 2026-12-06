<script setup lang="ts">
import BaseButton from '@/modules/base/components/BaseButton.vue';
import BaseModal from '@/modules/base/components/BaseModal.vue';
import { IconPlus } from '@tabler/icons-vue';
import { ref } from 'vue'
import QuestNewView from './QuestNewView.vue';

const open = ref<boolean>(false)

const openModalNewQuest = async () => {
    open.value = true
}

const closeModalNewQuest = async () => {
    open.value = false
}

</script>

<template>
    <h1>List quest</h1>
    <BaseButton @click="openModalNewQuest" class="flex aspect-square w-9 items-center justify-center p-0">
        <IconPlus size="1.25em" />
    </BaseButton>

    <!-- Quest creation modal -->
    <BaseModal v-model:open="open" title="Quest creation" :show_submit="false" :show_close="false">

        <QuestNewView @cancel="closeModalNewQuest" @submit="closeModalNewQuest"/>

    </BaseModal>
</template>

<style lang="scss" scoped></style>