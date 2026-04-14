<template>
  <div class="card">
    <h2 class="text-2xl font-bold mb-6">Live Video Stream</h2>

    <div class="bg-black rounded-lg overflow-hidden">
      <img
        :src="streamUrl"
        alt="Fish Tank Camera"
        class="w-full h-auto"
        @error="handleStreamError"
      />
    </div>

    <p v-if="streamError" class="text-red-400 text-sm mt-4">
      ⚠️ Unable to connect to camera stream. Ensure Node C is online and tunnel is configured.
    </p>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue'

const streamError = ref(false)

const streamUrl = computed(() => {
  // In production, replace with actual tunnel IP
  return 'http://localhost:8081/stream'
})

const handleStreamError = () => {
  streamError.value = true
}
</script>
