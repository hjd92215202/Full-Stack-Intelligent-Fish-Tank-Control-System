<template>
  <div class="card bg-red-900 border-2 border-red-600">
    <h2 class="text-2xl font-bold mb-6 text-red-200">⚠️ Emergency Control</h2>

    <div class="space-y-4">
      <button
        @click="forcePumpOff"
        class="btn btn-danger w-full text-lg py-3"
      >
        Force Pump OFF
      </button>

      <button
        @click="emergencyLock"
        class="btn bg-red-700 hover:bg-red-800 w-full text-lg py-3 font-bold"
      >
        🔒 EMERGENCY LOCK
      </button>

      <button
        @click="enableAutoMode"
        class="btn bg-blue-600 hover:bg-blue-700 w-full text-lg py-3"
      >
        Enable Auto Mode
      </button>
    </div>

    <p class="text-red-200 text-xs mt-6 bg-red-950 p-3 rounded">
      ⚠️ Emergency controls require valid API token. Use only in critical situations.
    </p>
  </div>
</template>

<script setup>
import { ref } from 'vue'

const emit = defineEmits(['command'])

const apiToken = ref('secret123')

const forcePumpOff = () => {
  emit('command', { action: 'pump_force_off', token: apiToken.value })
}

const emergencyLock = () => {
  if (confirm('Are you sure? This will lock the system in emergency mode.')) {
    emit('command', { action: 'emergency_lock', token: apiToken.value })
  }
}

const enableAutoMode = () => {
  emit('command', { action: 'auto_mode', token: apiToken.value })
}
</script>
