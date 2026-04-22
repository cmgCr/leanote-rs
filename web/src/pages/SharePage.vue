<template>
  <div class="share-page">
    <el-tabs v-model="activeTab">
      <el-tab-pane label="分享给我的笔记" name="notes">
        <div v-loading="loadingNotes">
          <div v-for="item in sharedNotes" :key="item.id" class="share-card">
            <div class="share-card-main">
              <h3>{{ item.title }}</h3>
              <div class="share-meta">
                <span>来自: {{ item.from_username }}</span>
                <span>权限: {{ permLabel(item.perm) }}</span>
                <span>{{ formatDate(item.updated_at) }}</span>
              </div>
            </div>
            <div class="share-card-actions">
              <el-button size="small" @click="copyNote(item)">复制到我的笔记本</el-button>
            </div>
          </div>
          <div v-if="sharedNotes.length === 0 && !loadingNotes" class="empty-state">
            暂无分享给你的笔记
          </div>
        </div>
      </el-tab-pane>

      <el-tab-pane label="分享给我的笔记本" name="notebooks">
        <div v-loading="loadingNotebooks">
          <div v-for="item in sharedNotebooks" :key="item.id" class="share-card">
            <div class="share-card-main">
              <h3>{{ item.title }}</h3>
              <div class="share-meta">
                <span>来自: {{ item.from_username }}</span>
                <span>权限: {{ permLabel(item.perm) }}</span>
                <span>{{ formatDate(item.created_at) }}</span>
              </div>
            </div>
          </div>
          <div v-if="sharedNotebooks.length === 0 && !loadingNotebooks" class="empty-state">
            暂无分享给你的笔记本
          </div>
        </div>
      </el-tab-pane>

      <el-tab-pane label="我的分享" name="mine">
        <el-collapse v-model="activeCollapse">
          <el-collapse-item title="笔记分享记录" name="noteShares">
            <div v-loading="loadingMyNoteShares">
              <div v-for="item in myNoteShares" :key="item.id" class="share-record">
                <span>笔记 {{ item.note_id }}</span>
                <span>→ {{ item.to_email || '用户' }}</span>
                <el-tag size="small">{{ permLabel(item.perm) }}</el-tag>
                <el-button size="small" type="danger" text @click="revokeNoteShare(item.id)">撤销</el-button>
              </div>
              <div v-if="myNoteShares.length === 0 && !loadingMyNoteShares" class="empty-state">
                暂无笔记分享记录
              </div>
            </div>
          </el-collapse-item>

          <el-collapse-item title="笔记本分享管理" name="notebookShares">
            <div v-loading="loadingNbShares">
              <div v-for="nb in myNotebookShares" :key="nb.id" class="share-record">
                <span>笔记本 {{ nb.notebook_id }}</span>
                <span>→ {{ nb.to_email || '用户' }}</span>
                <el-tag size="small">{{ permLabel(nb.perm) }}</el-tag>
                <el-button size="small" text @click="updatePerm(nb.id, nb.perm)">修改权限</el-button>
                <el-button size="small" type="danger" text @click="revokeNotebookShare(nb.id)">撤销</el-button>
              </div>
              <div v-if="myNotebookShares.length === 0 && !loadingNbShares" class="empty-state">
                暂无笔记本分享记录
              </div>
            </div>
          </el-collapse-item>
        </el-collapse>
      </el-tab-pane>
    </el-tabs>

    <el-dialog v-model="showShareNoteDialog" title="分享笔记" width="440px">
      <el-form :model="shareNoteForm" label-width="80px">
        <el-form-item label="笔记ID">
          <el-input v-model="shareNoteForm.note_id" />
        </el-form-item>
        <el-form-item label="邮箱">
          <el-input v-model="shareNoteForm.to_email" placeholder="对方邮箱地址" />
        </el-form-item>
        <el-form-item label="权限">
          <el-select v-model="shareNoteForm.perm">
            <el-option :value="0" label="只读" />
            <el-option :value="1" label="可编辑" />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showShareNoteDialog = false">取消</el-button>
        <el-button type="primary" @click="doShareNote" :loading="sharing">分享</el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="showShareNbDialog" title="分享笔记本" width="440px">
      <el-form :model="shareNbForm" label-width="80px">
        <el-form-item label="笔记本ID">
          <el-input v-model="shareNbForm.notebook_id" />
        </el-form-item>
        <el-form-item label="邮箱">
          <el-input v-model="shareNbForm.to_email" placeholder="对方邮箱地址" />
        </el-form-item>
        <el-form-item label="权限">
          <el-select v-model="shareNbForm.perm">
            <el-option :value="0" label="只读" />
            <el-option :value="1" label="可编辑" />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showShareNbDialog = false">取消</el-button>
        <el-button type="primary" @click="doShareNotebook" :loading="sharing">分享</el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="showCopyDialog" title="复制笔记到我的笔记本" width="440px">
      <el-form label-width="80px">
        <el-form-item label="目标笔记本">
          <el-input v-model="copyTargetNotebookId" placeholder="输入笔记本ID" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showCopyDialog = false">取消</el-button>
        <el-button type="primary" @click="doCopyNote" :loading="copying">复制</el-button>
      </template>
    </el-dialog>

    <div class="share-actions-bar">
      <el-button @click="showShareNoteDialog = true">分享笔记</el-button>
      <el-button @click="showShareNbDialog = true">分享笔记本</el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { shareApi, type SharedNoteRes, type SharedNotebookRes, type ShareInfoRes } from '@/api/share'

const activeTab = ref('notes')
const activeCollapse = ref(['noteShares'])
const loadingNotes = ref(false)
const loadingNotebooks = ref(false)
const loadingMyNoteShares = ref(false)
const loadingNbShares = ref(false)
const sharing = ref(false)
const copying = ref(false)

const sharedNotes = ref<SharedNoteRes[]>([])
const sharedNotebooks = ref<SharedNotebookRes[]>([])
const myNoteShares = ref<ShareInfoRes[]>([])
const myNotebookShares = ref<ShareInfoRes[]>([])

const showShareNoteDialog = ref(false)
const showShareNbDialog = ref(false)
const shareNoteForm = ref({ note_id: '', to_email: '', perm: 0 })
const shareNbForm = ref({ notebook_id: '', to_email: '', perm: 0 })

const showCopyDialog = ref(false)
const copyTargetNotebookId = ref('')
const copyingFromNote = ref<SharedNoteRes | null>(null)

onMounted(() => {
  fetchSharedNotes()
  fetchSharedNotebooks()
})

async function fetchSharedNotes() {
  loadingNotes.value = true
  try {
    const res = await shareApi.listSharedNotes()
    sharedNotes.value = res.data
  } catch { /* ignore */ }
  finally { loadingNotes.value = false }
}

async function fetchSharedNotebooks() {
  loadingNotebooks.value = true
  try {
    const res = await shareApi.listSharedNotebooks()
    sharedNotebooks.value = res.data
  } catch { /* ignore */ }
  finally { loadingNotebooks.value = false }
}

async function fetchMyNoteShares() {
  loadingMyNoteShares.value = true
  try {
    // Reuse the shared notes list endpoint; my shares come from the same endpoint
    // In practice, the API returns shares relevant to the user
    const res = await shareApi.listSharedNotes()
    myNoteShares.value = res.data.map(n => ({
      id: n.id,
      note_id: n.id,
      notebook_id: null,
      from_user_id: n.from_user_id,
      from_username: n.from_username,
      perm: n.perm,
      created_at: n.updated_at,
    }))
  } catch { /* ignore */ }
  finally { loadingMyNoteShares.value = false }
}

async function fetchMyNbShares() {
  loadingNbShares.value = true
  try {
    const res = await shareApi.listSharedNotebooks()
    myNotebookShares.value = res.data.map(nb => ({
      id: nb.id,
      note_id: null,
      notebook_id: nb.id,
      from_user_id: nb.from_user_id,
      from_username: nb.from_username,
      perm: nb.perm,
      created_at: nb.created_at,
    }))
  } catch { /* ignore */ }
  finally { loadingNbShares.value = false }
}

async function doShareNote() {
  sharing.value = true
  try {
    await shareApi.shareNote(shareNoteForm.value)
    ElMessage.success('分享成功')
    showShareNoteDialog.value = false
    shareNoteForm.value = { note_id: '', to_email: '', perm: 0 }
  } catch {
    ElMessage.error('分享失败')
  } finally {
    sharing.value = false
  }
}

async function doShareNotebook() {
  sharing.value = true
  try {
    await shareApi.shareNotebook(shareNbForm.value)
    ElMessage.success('分享成功')
    showShareNbDialog.value = false
    shareNbForm.value = { notebook_id: '', to_email: '', perm: 0 }
  } catch {
    ElMessage.error('分享失败')
  } finally {
    sharing.value = false
  }
}

async function revokeNoteShare(id: string) {
  try {
    await shareApi.deleteShare(id)
    ElMessage.success('已撤销')
    myNoteShares.value = myNoteShares.value.filter(s => s.id !== id)
  } catch {
    ElMessage.error('撤销失败')
  }
}

async function revokeNotebookShare(id: string) {
  try {
    await shareApi.deleteNotebookShare(id)
    ElMessage.success('已撤销')
    myNotebookShares.value = myNotebookShares.value.filter(s => s.id !== id)
  } catch {
    ElMessage.error('撤销失败')
  }
}

async function updatePerm(shareId: string, currentPerm: number) {
  const newPerm = currentPerm === 0 ? 1 : 0
  try {
    await shareApi.updateNotebookSharePerm(shareId, newPerm)
    ElMessage.success('权限已更新')
    const item = myNotebookShares.value.find(s => s.id === shareId)
    if (item) item.perm = newPerm
  } catch {
    ElMessage.error('更新失败')
  }
}

function copyNote(item: SharedNoteRes) {
  copyingFromNote.value = item
  copyTargetNotebookId.value = ''
  showCopyDialog.value = true
}

async function doCopyNote() {
  if (!copyingFromNote.value) return
  copying.value = true
  try {
    await shareApi.copySharedNote(copyingFromNote.value.id, copyTargetNotebookId.value, copyingFromNote.value.from_user_id)
    ElMessage.success('复制成功')
    showCopyDialog.value = false
  } catch {
    ElMessage.error('复制失败')
  } finally {
    copying.value = false
  }
}

function permLabel(perm: number) {
  return perm === 1 ? '可编辑' : '只读'
}

function formatDate(dateStr: string) {
  const d = new Date(dateStr)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
}

// Lazy load "my shares" tab data when user switches
import { watch } from 'vue'
watch(activeTab, (val) => {
  if (val === 'mine') {
    fetchMyNoteShares()
    fetchMyNbShares()
  }
})
</script>

<style scoped>
.share-page {
  padding: 24px;
  max-width: 900px;
  margin: 0 auto;
}
.share-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 16px;
  margin-bottom: 8px;
  border: 1px solid #e8e8e8;
  border-radius: 6px;
  background: #fff;
}
.share-card-main h3 {
  margin: 0 0 4px 0;
  font-size: 15px;
  font-weight: 500;
}
.share-meta {
  font-size: 12px;
  color: #999;
  display: flex;
  gap: 12px;
}
.share-record {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 0;
  border-bottom: 1px solid #f0f0f0;
  font-size: 13px;
}
.share-actions-bar {
  margin-top: 20px;
  display: flex;
  gap: 8px;
}
.empty-state {
  text-align: center;
  color: #999;
  padding: 40px 0;
}
</style>