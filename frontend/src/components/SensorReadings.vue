<template>
  <div class="card">
    <h2 class="text-2xl font-bold mb-6">Sensor Readings</h2>

    <div class="grid grid-cols-2 gap-6">
      <div class="bg-gray-700 rounded-lg p-6">
        <p class="text-gray-400 text-sm mb-2">Temperature</p>
        <p class="text-4xl font-bold">{{ temp.toFixed(1) }}°C</p>
        <p class="text-gray-500 text-xs mt-2">DS18B20 Sensor</p>
      </div>

      <div class="bg-gray-700 rounded-lg p-6">
        <p class="text-gray-400 text-sm mb-2">Water Level</p>
        <p :class="['text-3xl font-bold', levelClass]">{{ level.toUpperCase() }}</p>
        <p class="text-gray-500 text-xs mt-2">XKC-Y25 Sensors</p>
      </div>
    </div>

    <div class="mt-6 bg-gray-700 rounded-lg p-4">
      <div class="flex justify-between items-center">
        <span class="text-gray-400">Pump Status</span>
        <span :class="['badge', pumpActive ? 'badge-online' : 'bg-gray-600']">
          {{ pumpActive ? 'RUNNING' : 'IDLE' }}
        </span>
      </div>
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue'

defineProps({
  temp: Number,
  level: String,
  pumpActive: Boolean
})

const levelClass = computed(() => {
  switch (props.level) {
    case 'low':
      return 'status-warning'
    case 'high':
      return 'status-warning'
    case 'critical':
      return 'status-critical'
    default:
      return 'status-normal'
  }
})

const props = defineProps({
  temp: Number,
  level: String,
  pumpActive: Boolean
})
</script>
