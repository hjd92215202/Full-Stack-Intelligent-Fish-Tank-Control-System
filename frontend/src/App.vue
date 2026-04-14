<template>
  <div class="min-h-screen bg-gray-900 p-8">
    <div class="max-w-6xl mx-auto">
      <h1 class="text-4xl font-bold mb-8 text-center">🐠 Fish Tank Control System</h1>

      <Dashboard :state="currentState" @command="sendCommand" />
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from 'vue'
import Dashboard from './components/Dashboard.vue'
import { fetchState } from './utils/api.js'

const currentState = ref(null)
let pollInterval = null

const loadState = async () => {
  try {
    const response = await fetchState()
    if (response.data.success) {
      currentState.value = response.data.data
    }
  } catch (error) {
    console.error('Failed to fetch state:', error)
  }
}

const sendCommand = async (action, token) => {
  try {
    const response = await fetch('/api/command', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ action, token })
    })
    const data = await response.json()
    if (data.success) {
      await loadState()
    }
  } catch (error) {
    console.error('Command failed:', error)
  }
}

onMounted(() => {
  loadState()
  pollInterval = setInterval(loadState, 1000)
})

onUnmounted(() => {
  if (pollInterval) clearInterval(pollInterval)
})
</script>
