<template>
  <div class="card">
    <h2 class="text-2xl font-bold mb-6">Node Status</h2>

    <div class="space-y-4">
      <div v-for="(node, name) in nodes" :key="name" class="bg-gray-700 rounded-lg p-4 flex justify-between items-center">
        <div>
          <p class="font-semibold">Node {{ name }}</p>
          <p class="text-gray-400 text-sm">Last seen: {{ formatTime(node.last_seen) }}</p>
        </div>
        <span :class="['badge', node.status === 'online' ? 'badge-online' : 'badge-offline']">
          {{ node.status.toUpperCase() }}
        </span>
      </div>
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue'

const props = defineProps({
  nodes: Object
})

const formatTime = (isoString) => {
  const date = new Date(isoString)
  return date.toLocaleTimeString()
}
</script>
