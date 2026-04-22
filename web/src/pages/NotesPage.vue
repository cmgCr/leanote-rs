<template>
  <div style="display: flex; height: 100%;">
    <div class="note-list">
      <div
        v-for="note in noteStore.notes"
        :key="note.id"
        :class="['note-item', { active: noteStore.currentNote?.id === note.id }]"
        @click="selectNote(note.id)"
      >
        <div class="title">{{ note.title || '无标题' }}</div>
        <div class="meta">{{ formatDate(note.updated_at) }}</div>
      </div>
      <div v-if="noteStore.notes.length === 0" class="empty-list">
        暂无笔记
      </div>
    </div>
    <div class="editor-area" v-if="noteStore.currentNote">
      <input
        class="note-title-input"
        v-model="title"
        @blur="saveTitle"
        placeholder="笔记标题"
      />
      <div class="editor-toolbar">
        <el-button-group>
          <el-button size="small" @click="editor?.chain().focus().toggleBold().run()" :type="editor?.isActive('bold') ? 'primary' : ''">B</el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleItalic().run()" :type="editor?.isActive('italic') ? 'primary' : ''">I</el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleHeading({ level: 2 }).run()" :type="editor?.isActive('heading', { level: 2 }) ? 'primary' : ''">H2</el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleBulletList().run()" :type="editor?.isActive('bulletList') ? 'primary' : ''">列表</el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleBlockquote().run()" :type="editor?.isActive('blockquote') ? 'primary' : ''">引用</el-button>
          <el-button size="small" @click="editor?.chain().focus().toggleCodeBlock().run()" :type="editor?.isActive('codeBlock') ? 'primary' : ''">代码</el-button>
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
import { ref, watch, onBeforeUnmount } from 'vue'
import { useEditor, EditorContent } from '@tiptap/vue-3'
import StarterKit from '@tiptap/starter-kit'
import Placeholder from '@tiptap/extension-placeholder'
import { useNoteStore } from '@/stores/note'

const noteStore = useNoteStore()
const title = ref('')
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

watch(() => noteStore.currentNote, (note) => {
  if (note) {
    title.value = note.title || ''
    editor.value?.commands.setContent(note.content || '')
  }
}, { immediate: true })

function saveTitle() {
  if (!noteStore.currentNote || title.value === noteStore.currentNote.title) return
  noteStore.updateNote(noteStore.currentNote.id, { title: title.value })
}

function selectNote(id: string) {
  noteStore.fetchNote(id)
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