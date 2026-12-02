<script setup lang="ts">
import { fmt, finite } from "~/utils/model";
withDefaults(defineProps<{ value: unknown; unit?: string; digits?: number }>(), { digits: 0, unit: "" });
</script>
<template><span class="signature-value"><span class="signature-digits">{{ fmt(value,digits) }}</span><span v-if="finite(value) && unit" class="signature-unit">{{ unit }}</span></span></template>
