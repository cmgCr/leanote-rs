<template>
  <div class="main-layout">
    <aside class="sidebar">
      <div class="sidebar-header">
        <h1><router-link to="/" style="color: #333; text-decoration: none;">Leanote</router-link></h1>
        <div style="display: flex; gap: 4px;">
          <router-link to="/blog">
            <el-button size="small" :icon="Reading" circle title="我的博客" />
          </router-link>
          <router-link to="/share">
            <el-button size="small" :icon="Share" circle title="分享" />
          </router-link>
          <router-link v-if="isAdmin" to="/admin">
            <el-button size="small" :icon="Setting" circle title="管理" />
          </router-link>
          <el-dropdown @command="handleCommand">
            <el-button :icon="Plus" circle size="small" />
          <template #dropdown>
            <el-dropdown-menu>
              <el-dropdown-item command="notebook">新建笔记本</el-dropdown-item>
              <el-dropdown-item command="note">新建笔记</el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>
        </div>
      </div>
      <div class="notebook-tree">
        <el-tree
          :data="notebookStore.tree"
          node-key="id"
          :props="{ label: 'title', children: 'children' }"
          highlight-current
          default-expand-all
          :expand-on-click-node="false"
          @node-click="handleNotebookClick"
          @node-contextmenu="handleContextMenu"
        >
          <template #default="{ data }">
            <span class="tree-node">
              <el-icon size="14"><Folder /></el-icon>
              <span class="tree-label">{{ data.title }}</span>
              <span class="more-btn" @click.stop="showContext($event, data)">
                <el-icon size="12"><More /></el-icon>
              </span>
            </span>
          </template>
        </el-tree>
      </div>
      <div class="sidebar-footer">
        <el-dropdown @command="handleUserCommand">
          <span class="user-info">
            <el-icon><User /></el-icon>
            {{ userEmail }}
          </span>
          <template #dropdown>
            <el-dropdown-menu>
              <el-dropdown-item command="logout">退出登录</el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>
      </div>
    </aside>
    <div class="content-area">
      <router-view />
    </div>

    <teleport to="body">
      <div v-if="ctx.visible" class="ctx-overlay" @click="ctx.visible = false" @contextmenu.prevent="ctx.visible = false">
        <div class="ctx-menu" :style="{ left: ctx.x + 'px', top: ctx.y + 'px' }">
          <div class="ctx-item" @click="handleSubNotebook">新建子笔记本</div>
          <div class="ctx-item" @click="handleRename">重命名</div>
          <div class="ctx-item ctx-danger" @click="handleDelete">删除</div>
        </div>
      </div>
    </teleport>
  </div>
</template>

<script setup lang="ts">
import { onMounted, computed, reactive, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus, Folder, More, User, Reading, Share, Setting } from '@element-plus/icons-vue'
import { useNotebookStore } from '@/stores/notebook'
import { useNoteStore } from '@/stores/note'
import { useAuthStore } from '@/stores/auth'

const router = useRouter()
const auth = useAuthStore()
const notebookStore = useNotebookStore()
const noteStore = useNoteStore()
const isAdmin = computed(() => auth.isAdmin)
const ctx = reactive({ visible: false, x: 0, y: 0, data: null as any })
const userEmail = computed(() => localStorage.getItem('user_email') || '')

const currentNotebookId = computed(() => noteStore.currentNotebookId || notebookStore.notebooks[0]?.id || '')

onMounted(() => {
  notebookStore.fetchNotebooks()
  noteStore.fetchNotes()
})

function handleNotebookClick(data: any) {
  noteStore.currentNotebookId = data.id
  noteStore.fetchNotes({ notebook_id: data.id })
}

function handleContextMenu(_node: any, data: any, e: MouseEvent) {
  e.preventDefault()
  ctx.x = e.clientX
  ctx.y = e.clientY
  ctx.data = data
  ctx.visible = true
}

function showContext(e: MouseEvent, data: any) {
  ctx.x = e.clientX
  ctx.y = e.clientY
  ctx.data = data
  ctx.visible = true
}

async function handleSubNotebook() {
  ctx.visible = false
  if (!ctx.data) return
  try {
    const { value } = await ElMessageBox.prompt('请输入笔记本名称', '新建子笔记本')
    if (value) {
      await notebookStore.createNotebook(value, ctx.data.id)
      ElMessage.success('创建成功')
    }
  } catch {}
}

async function handleRename() {
  ctx.visible = false
  if (!ctx.data) return
  try {
    const { value } = await ElMessageBox.prompt('请输入新名称', '重命名', { inputValue: ctx.data.title })
    if (value) {
      await notebookStore.updateNotebook(ctx.data.id, { title: value })
    }
  } catch {}
}

async function handleDelete() {
  ctx.visible = false
  if (!ctx.data) return
  try {
    await ElMessageBox.confirm('确定删除此笔记本？', '确认', { type: 'warning' })
    await notebookStore.deleteNotebook(ctx.data.id)
    ElMessage.success('已删除')
  } catch {}
}

async function handleCommand(cmd: string) {
  if (cmd === 'notebook') {
    try {
      const { value } = await ElMessageBox.prompt('请输入笔记本名称', '新建笔记本')
      if (value) {
        await notebookStore.createNotebook(value)
        ElMessage.success('创建成功')
      }
    } catch {}
  } else if (cmd === 'note') {
    const nbId = currentNotebookId.value || notebookStore.notebooks[0]?.id
    if (!nbId) {
      ElMessage.warning('请先创建一个笔记本')
      return
    }
    await noteStore.createNote({ notebook_id: nbId, title: '无标题笔记', content: '' })
    noteStore.fetchNotes({ notebook_id: nbId })
  }
}

function handleUserCommand(cmd: string) {
  if (cmd === 'logout') {
    auth.logout()
    router.push('/login')
  }
}
</script>

<style scoped>
.main-layout {
  display: flex;
  height: 100vh;
}
.sidebar {
  width: 260px;
  background: #fafafa;
  border-right: 1px solid #e0e0e0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.sidebar-header {
  padding: 12px 16px;
  border-bottom: 1px solid #e0e0e0;
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.sidebar-header h1 {
  font-size: 16px;
  font-weight: 600;
  color: #333;
  margin: 0;
}
.notebook-tree {
  flex: 1;
  overflow-y: auto;
  padding: 4px 0;
}
.sidebar-footer {
  padding: 10px 16px;
  border-top: 1px solid #e0e0e0;
  background: #fafafa;
}
.user-info {
  cursor: pointer;
  color: #666;
  font-size: 13px;
  display: flex;
  align-items: center;
  gap: 6px;
}
.tree-node {
  display: flex;
  align-items: center;
  gap: 4px;
  flex: 1;
  overflow: hidden;
}
.tree-label {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
}
.more-btn {
  opacity: 0;
  cursor: pointer;
  font-size: 12px;
  color: #999;
  display: flex;
  align-items: center;
}
.tree-node:hover .more-btn {
  opacity: 1;
}
.content-area {
  flex: 1;
  overflow: hidden;
}
.ctx-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 9998;
}
.ctx-menu {
  position: fixed;
  z-index: 9999;
  background: #fff;
  border: 1px solid #e0e0e0;
  border-radius: 4px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.12);
  padding: 4px 0;
  min-width: 140px;
}
.ctx-item {
  padding: 6px 16px;
  cursor: pointer;
  font-size: 13px;
  color: #333;
}
.ctx-item:hover {
  background: #f0f0f0;
}
.ctx-danger {
  color: #f56c6c;
}
.ctx-danger:hover {
  background: #fef0f0;
}
</style>