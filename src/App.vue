<script setup lang="ts">
import { ref, onMounted } from "vue";
import { listen } from "@tauri-apps/api/event";

const isTyping = ref(false);
let typingTimer: number | null = null;

onMounted(async () => {
  // 监听 Rust 后端发送的按键按下事件
  await listen("key-down", () => {
    isTyping.value = true;
    
    // 如果有正在进行的计时器，先清除
    if (typingTimer) {
      clearTimeout(typingTimer);
    }
    
    // 200ms 内没有新按键则停止“打字”状态
    typingTimer = window.setTimeout(() => {
      isTyping.value = false;
      typingTimer = null;
    }, 200);
  });

  // 也可以监听 key-up 来实现更精细的控制，但对于视频播放来说，
  // key-down + timeout 通常能提供更平滑的视觉效果
});
</script>

<template>
  <div class="pet-container">
    <!-- 使用视频作为背景/形象 -->
    <!-- 模拟按键同步：打字时播放视频，不打字时暂停或切换状态 -->
    <video 
      src="/bobo.mp4" 
      autoplay 
      loop 
      muted 
      playsinline
      :class="{ 'typing-active': isTyping }"
      class="bobo-video"
    ></video>
    
    <!-- 如果视频本身就是打字动作，我们可以通过控制播放速度或滤镜来增强反馈 -->
    <div v-if="isTyping" class="typing-indicator">
      ⌨️ Typing...
    </div>
  </div>
</template>

<style>
/* 确保窗口背景透明 */
:root {
  background-color: transparent !important;
}

body {
  margin: 0;
  padding: 0;
  overflow: hidden;
  background-color: transparent !important;
}

.pet-container {
  width: 100vw;
  height: 100vh;
  display: flex;
  justify-content: center;
  align-items: center;
  position: relative;
  /* 允许拖拽窗口（Tauri 特性） */
  data-tauri-drag-region;
}

.bobo-video {
  width: 100%;
  height: 100%;
  object-fit: contain;
  transition: transform 0.1s ease;
  /* 默认低亮度或静止感 */
  filter: grayscale(0.5);
}

.bobo-video.typing-active {
  /* 打字时变亮并轻微放大 */
  filter: grayscale(0);
  transform: scale(1.05);
}

.typing-indicator {
  position: absolute;
  bottom: 20px;
  background: rgba(0, 0, 0, 0.5);
  color: white;
  padding: 4px 8px;
  border-radius: 4px;
  font-size: 12px;
  pointer-events: none;
}
</style>
