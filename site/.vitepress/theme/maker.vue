<script setup lang="ts">
import { withBase } from "vitepress"
</script>

<template>
  <p class="maker">
    <a href="https://github.com/thesoftpulze">
      <img :src="withBase('/brand/thesoftpulze-mark.svg')" alt="" width="22" height="22" />
      <span>A free and open-source product of <strong>The SoftPulze</strong></span>
    </a>
  </p>
</template>

<style scoped>
.maker {
  margin: 0;
}
.maker a {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  min-height: 44px;
  color: var(--quiet);
  font-size: 14px;
  text-decoration: none;
}
.maker a:hover {
  color: var(--accent);
}
.maker strong {
  color: var(--ink);
  font-weight: 600;
}
</style>
