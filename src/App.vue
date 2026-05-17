<script setup lang="ts">
import { ref, onMounted } from "vue";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";

/** 窗口最小/最大逻辑尺寸 — 与 tauri.conf.json 保持一致 */
const MIN_SIZE = 80;
const MAX_SIZE = 600;
/** 每次滚轮缩放的步长（逻辑像素） */
const ZOOM_STEP = 20;

/**
 * 动画帧状态：
 *   0 = 待机 (bobo_body)
 *   1 = 抬爪 (bobo_paw_up)
 *   2 = 按爪 (bobo_paw_down)
 */
const currentFrame = ref(0);
const isTyping = ref(false);
let typingTimer: number | null = null;

/** 是否显示装饰边框 */
const showBorder = ref(false);
let borderTimer: number | null = null;

const appWindow = getCurrentWindow();

onMounted(async () => {
  // 监听后端转发的全局键盘事件
  await listen<{ kind: string; key: string }>("key-event", (event) => {
    if (event.payload.kind === "Press") {
      isTyping.value = true;
      currentFrame.value = currentFrame.value === 1 ? 2 : 1;

      if (typingTimer) clearTimeout(typingTimer);
      typingTimer = window.setTimeout(() => {
        isTyping.value = false;
        currentFrame.value = 0;
        typingTimer = null;
      }, 300);
    }
  });

  try {
    await invoke("start_listening");
  } catch (err) {
    console.error("Failed to start keyboard listening:", err);
  }
});

// ────────────────────────────────────────────
// 拖拽：左键 mousedown → 启动原生窗口拖拽
// ────────────────────────────────────────────
const startDrag = async (e: MouseEvent) => {
  if (e.button === 0) {
    await appWindow.startDragging();
  }
};

// ────────────────────────────────────────────
// 双击切换边框，5 秒后自动隐藏
// ────────────────────────────────────────────
const toggleBorder = () => {
  showBorder.value = !showBorder.value;

  if (borderTimer) {
    clearTimeout(borderTimer);
    borderTimer = null;
  }

  if (showBorder.value) {
    borderTimer = window.setTimeout(() => {
      showBorder.value = false;
      borderTimer = null;
    }, 5000);
  }
};

// ────────────────────────────────────────────
// 滚轮缩放：等比改变窗口宽高
// ────────────────────────────────────────────
const handleWheel = async (e: WheelEvent) => {
  e.preventDefault();
  try {
    const factor = await appWindow.scaleFactor();
    const physicalSize = await appWindow.innerSize();
    const logicalWidth = physicalSize.width / factor;

    // 向上滚 = 放大，向下滚 = 缩小
    const delta = e.deltaY < 0 ? ZOOM_STEP : -ZOOM_STEP;
    const newSize = Math.round(
      Math.max(MIN_SIZE, Math.min(MAX_SIZE, logicalWidth + delta)),
    );

    await appWindow.setSize(new LogicalSize(newSize, newSize));
  } catch {
    // 静默忽略
  }
};
</script>

<template>
  <div class="bobo-container" @wheel.prevent="handleWheel" @dblclick.prevent="toggleBorder">
    <img
      v-if="currentFrame === 0"
      src="/bobo_body.PNG"
      :class="['bobo-frame', { 'with-border': showBorder }]"
      draggable="false"
      @mousedown="startDrag"
    />
    <img
      v-if="currentFrame === 1"
      src="/bobo_paw_up.PNG"
      :class="['bobo-frame', { 'with-border': showBorder }]"
      draggable="false"
      @mousedown="startDrag"
    />
    <img
      v-if="currentFrame === 2"
      src="/bobo_paw_down.PNG"
      :class="['bobo-frame', { 'with-border': showBorder }]"
      draggable="false"
      @mousedown="startDrag"
    />
  </div>
</template>

<style>
:root {
  background-color: transparent !important;
}

body {
  margin: 0;
  padding: 0;
  overflow: hidden;
  background-color: transparent !important;
}

.bobo-container {
  width: 100vw;
  height: 100vh;
  display: flex;
  justify-content: center;
  align-items: center;
}

/*
 * 不使用 object-fit: contain — 让 img 元素本身贴合图片内容
 * 这样边框会紧贴图片的实际边缘，上下左右一致
 */
.bobo-frame {
  max-width: 100%;
  max-height: 100%;
  user-select: none;
  -webkit-user-drag: none;
  cursor: grab;
  transition: box-shadow 0.2s ease;
}

.bobo-frame:active {
  cursor: grabbing;
}

/*
 * 双击显示的装饰边框 — 使用 box-shadow 不影响布局
 * 紧贴图片四周，上下左右完全一致
 */
.bobo-frame.with-border {
  box-shadow:
    0 0 0 2px rgba(255, 160, 60, 0.85),
    0 0 8px rgba(255, 160, 60, 0.3);
  border-radius: 4px;
}
</style>
