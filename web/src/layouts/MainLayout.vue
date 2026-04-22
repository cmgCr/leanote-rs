<template>
  <div class="main-layout">
    <aside class="sidebar">
      <div class="sidebar-header">
        <h1>Leanote</h1>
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
      <div class="notebook-tree">
        <el-tree
          :data="notebookStore.tree"
          node-key="id"
          :props="{ label: 'title', children: 'children' }"
          highlight-current
          default-expand-all
          @node-click="handleNotebookClick"
        >
          <template #default="{ node, data }">
            <span class="tree-node">
              <el-icon><Folder /></el-icon>
              <span>{{ data.title }}</span>
              <el-dropdown trigger="click" @command="(cmd: string) => handleNotebookCommand(cmd, data)">
                <el-icon class="more-btn" @click.stop><More /></el-icon>
                <template #dropdown>
                  <el-dropdown-menu>
                    <el-dropdown-item command="rename">重命名</el-dropdown-item>
                    <el-dropdown-item command="delete" divided>删除</el-dropdown-item>
                  </el-dropdown-menu>
                </template>
              </el-dropdown>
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
  </div>
</template>

<script setup lang="ts">
import { onMounted, computed } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus, Folder, More, User } from '@element-plus/icons-vue'
import { useNotebookStore } from '@/stores/notebook'
import { useNoteStore } from '@/stores/note'
import { useAuthStore } from '@/stores/auth'

const router = useRouter()
const auth = useAuthStore()
const notebookStore = useNotebookStore()
const noteStore = useNoteStore()
const userEmail = computed(() => localStorage.getItem('user_email') || '')

const selectedNotebookId = computed(() => {
  return noteStore.notes[0]?.notebook_id || ''
})

onMounted(() => {
  notebookStore.fetchNotebooks()
  noteStore.fetchNotes()
})

function handleNotebookClick(data: any) {
  noteStore.fetchNotes({ notebook_id: data.id })
}

async function handleNotebookCommand(cmd: string, data: any) {
  if (cmd === 'delete') {
    try {
      await ElMessageBox.confirm('确定删除此笔记本？', '确认', { type: 'warning' })
      await notebookStore.deleteNotebook(data.id)
      ElMessage.success('已删除')
    } catch {}
  } else if (cmd === 'rename') {
    try {
      const { value } = await ElMessageBox.prompt('请输入新名称', '重命名', { inputValue: data.title })
      if (value) {
        await notebookStore.updateNotebook(data.id, { title: value })
      }
    } catch {}
  }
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
    const nbId = selectedNotebookId.value || notebookStore.notebooks[0]?.id
    if (!nbId) {
      ElMessage.warning('请先创建一个笔记本')
      return
    }
    const note = await noteStore.createNote({
      notebook_id: nbId,
      title: '无标题笔记',
      content: '',
    })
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