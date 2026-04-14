<template>
  <div class="grid grid-cols-1 lg:grid-cols-2 gap-8">
    <div class="lg:col-span-2">
      <SensorReadings v-if="state" :temp="state.temp" :level="state.level" />
    </div>

    <NodeStatus v-if="state" :nodes="state.nodes" />

    <EmergencyControl @command="$emit('command', $event.action, $event.token)" />

    <div class="lg:col-span-2">
      <VideoStream />
    </div>
  </div>
</template>

<script setup>
import SensorReadings from './SensorReadings.vue'
import NodeStatus from './NodeStatus.vue'
import EmergencyControl from './EmergencyControl.vue'
import VideoStream from './VideoStream.vue'

defineProps({
  state: Object
})

defineEmits(['command'])
</script>
