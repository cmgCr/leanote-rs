<template>
  <div style="display: flex; height: 100%;">
    <div class="note-list">
      <div class="note-list-header">
        <span>笔记列表</span>
        <el-button size="small" :icon="Plus" @click="createNote" />
      </div>
      <div
        v-for="note in noteStore.notes"
        :key="note.id"
        :class="['note-item', { active: noteStore.currentNote?.id === note.id }]"
        @click="selectNote(note.id)"
      >
        <div class="title">{{ note.title || '无标题' }}</div>
        <div class="meta">
          <span>{{ formatDate(note.updated_at) }}</span>
          <el-tag v-if="note.is_blog" size="small" type="success">博客</el-tag>
        </div>
      </div>
      <div v-if="noteStore.notes.length === 0" class="empty-list">
        暂无笔记，点击 + 创建
      </div>
    </div>
    <div class="editor-area" v-if="noteStore.currentNote">
      <div class="editor-header">
        <input class="note-title-input" v-model="title" @blur="saveTitle" placeholder="笔记标题" />
        <div class="editor-actions">
          <el-switch v-model="isBlog" active-text="博客" inactive-text="" @change="toggleBlog" />
          <el-button size="small" :icon="Delete" @click="handleDelete" type="danger" plain />
        </div>
      </div>
      <div class="tags-bar" v-if="noteStore.currentNote">
        <el-tag
          v-for="tag in noteStore.currentNote.tags"
          :key="tag"
          size="small"
          closable
          @close="removeTag(tag)"
          style="margin-right: 4px;"
        >
          {{ tag }}
        </el-tag>
        <el-input
          v-if="showTagInput"
          ref="tagInputRef"
          v-model="newTag"
          size="small"
          style="width: 100px"
          @keyup.enter="addTag"
          @blur="addTag"
        />
        <el-button v-else size="small" :icon="Plus" @click="showTagInput = true" />
      </div>
      <div class="editor-toolbar">
        <el-button-group>
          <el-button size="small" @click="editor?.chain().focus().toggleBold().run()" :type="editor?.isActive('bold') ? 'primary' : ''">B</el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleItalic().run()" :type="editor?.isActive('italic') ? 'primary' : ''"><em>I</em></el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleHeading({ level: 2 }).run()" :type="editor?.isActive('heading', { level: 2 }) ? 'primary' : ''">H2</el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleBulletList().run()" :type="editor?.isActive('bulletList') ? 'primary' : ''">UL</el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleOrderedList().run()" :type="editor?.isActive('orderedList') ? 'primary' : ''">OL</el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleBlockquote().run()" :type="editor?.isActive('blockquote') ? 'primary' : ''"> Quote</el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleCodeBlock().run()" :type="editor?.isActive('codeBlock') ? 'primary' : ''">&lt;/&gt;</el-button>
        </el-button-group>
      </div>
      <EditorContent :editor="editor" class="editor-content" />
    </div>
    <div v-else class="editor-area empty-editor">
      <p>选择或创建一篇笔记</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch, onBeforeUnmount, nextTick, computed } from 'vue'
import { useEditor, EditorContent } from '@tiptap/vue-3'
import StarterKit from '@tiptap/starter-kit'
import Placeholder from '@tiptap/extension-placeholder'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus, Delete } from '@element-plus/icons-vue'
import { useNoteStore } from '@/stores/note'
import type { NoteRes } from '@/api/notes'

const noteStore = useNoteStore()
const title = ref('')
const isBlog = ref(false)
const newTag = ref('')
const showTagInput = ref(false)
const tagInputRef = ref()
let saveTimer: ReturnType<typeof setTimeout> | null = null

const editor = useEditor({
  extensions: [
    StarterKit,
    Placeholder.configure({ placeholder: '开始写点什么...' }),
  ],
  content: '',
  onUpdate: ({ editor }) => {
    if (!noteStore.currentNote) return
    if (saveTimer) clearTimeout(saveTimer)
    saveTimer = setTimeout(() => {
      noteStore.updateNote(noteStore.currentNote!.id, {
        content: editor.getHTML(),
      })
    }, 1000)
  },
})

watch(() => noteStore.currentNote, (note: NoteRes | null) => {
  if (note) {
    title.value = note.title || ''
    isBlog.value = note.is_blog
    editor.value?.commands.setContent(note.content || '')
  }
}, { immediate: true })

watch(showTagInput, async (v) => {
  if (v) {
    await nextTick()
    tagInputRef.value?.focus()
  }
})

function selectNote(id: string) {
  noteStore.fetchNote(id)
}

function saveTitle() {
  if (!noteStore.currentNote || title.value === noteStore.currentNote.title) return
  noteStore.updateNote(noteStore.currentNote.id, { title: title.value })
}

async function toggleBlog(val: boolean) {
  if (!noteStore.currentNote) return
  await noteStore.updateNote(noteStore.currentNote.id, { is_blog: val })
}

async function createNote() {
  const nbId = noteStore.currentNote?.notebook_id || ''
  if (!nbId) {
    ElMessage.warning('请先选择一个笔记本')
    return
  }
  await noteStore.createNote({ notebook_id: nbId, title: '无标题笔记', content: '' })
  noteStore.fetchNotes({ notebook_id: nbId })
}

async function handleDelete() {
  if (!noteStore.currentNote) return
  try {
    await ElMessageBox.confirm('确定删除此笔记？', '确认', { type: 'warning' })
    const nbId = noteStore.currentNote.notebook_id
    await noteStore.deleteNote(noteStore.currentNote.id)
    noteStore.fetchNotes({ notebook_id: nbId })
  } catch {}
}

function addTag() {
  if (!newTag.value.trim() || !noteStore.currentNote) return
  const tags = [...noteStore.currentNote.tags, newTag.value.trim()]
  noteStore.updateNote(noteStore.currentNote.id, { tags })
  newTag.value = ''
  showTagInput.value = false
}

function removeTag(tag: string) {
  if (!noteStore.currentNote) return
  const tags = noteStore.currentNote.tags.filter(t => t !== tag)
  noteStore.updateNote(noteStore.currentNote.id, { tags })
}

function formatDate(dateStr: string) {
  const d = new Date(dateStr)
  return `${d.getMonth() + 1}/${d.getDate()} ${d.getHours()}:${String(d.getMinutes()).padStart(2, '0')}`
}

onBeforeUnmount(() => {
  if (saveTimer) clearTimeout(saveTimer)
  editor.value?.destroy()
})
</script>

<style scoped>
.note-list {
  width: 280px;
  border-right: 1px solid #e0e0e0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.note-list-header {
  padding: 8px 12px;
  border-bottom: 1px solid #e0e0e0;
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 13px;
  color: #666;
}
.note-item {
  padding: 10px 12px;
  cursor: pointer;
  border-bottom: 1px solid #f0f0f0;
}
.note-item:hover {
  background: #f5f5f5;
}
.note-item.active {
  background: #e6f7ff;
}
.note-item .title {
  font-size: 13px;
  font-weight: 500;
  color: #333;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.note-item .meta {
  font-size: 11px;
  color: #999;
  margin-top: 4px;
  display: flex;
  align-items: center;
  gap: 6px;
}
.empty-list {
  padding: 40px 16px;
  text-align: center;
  color: #999;
  font-size: 13px;
}
.editor-area {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.editor-header {
  padding: 8px 16px;
  border-bottom: 1px solid #e0e0e0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
.note-title-input {
  flex: 1;
  border: none;
  font-size: 18px;
  font-weight: 600;
  outline: none;
  padding: 4px 0;
}
.editor-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}
.tags-bar {
  padding: 4px 16px;
  border-bottom: 1px solid #f0f0f0;
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px;
}
.editor-toolbar {
  padding: 6px 16px;
  border-bottom: 1px solid #e0e0e0;
}
.editor-content {
  flex: 1;
  overflow-y: auto;
  padding: 16px 24px;
}
.empty-editor {
  display: flex;
  align-items: center;
  justify-content: center;
  color: #999;
  font-size: 14px;
}
.empty-editor p {
  margin: 0;
}
</style>