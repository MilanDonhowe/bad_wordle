<!--
    Filename: Banter.vue
    Info: Widget to display AI Agent banter messages.
-->
<script setup lang="ts">
import { VueSpinnerDots } from "vue3-spinners"
defineProps<{
    AgentResponse: String
}>()

</script>
<template>
<div class="AI">
    <VueSpinnerDots :size=20 v-if="AgentResponse === 'loading'" />
    {{ AgentResponse }}
</div>
</template>
<style scoped>
.AI {
    background-color: rgba(240,128,128,0.5);
    border-radius: 1em;
    padding: 1em;
    font-size: 1.25em;

}
</style>