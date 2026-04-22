import { defineStore } from 'pinia'
import { ref } from 'vue'
import { noteApi, type NoteRes } from '@/api/notes'

export const useNoteStore = defineStore('note', () => {
  const notes = ref<NoteRes[]>([])
  const currentNote = ref<NoteRes | null>(null)
  const currentNotebookId = ref<string | null>(null)
  const loading = ref(false)

  async function fetchNotes(params?: { notebook_id?: string; page?: number; limit?: number }) {
    loading.value = true
    currentNote.value = null
    try {
      const res = await noteApi.list(params)
      notes.value = res.data
    } finally {
      loading.value = false
    }
  }

  async function fetchNote(id: string) {
    const res = await noteApi.get(id)
    currentNote.value = res.data
    return res.data
  }

  async function createNote(data: { notebook_id: string; title: string; content?: string; tags?: string[] }) {
    const res = await noteApi.create(data)
    notes.value.unshift(res.data)
    currentNote.value = res.data
    currentNotebookId.value = data.notebook_id
    return res.data
  }

  async function updateNote(id: string, data: { title?: string; content?: string; notebook_id?: string; tags?: string[]; is_blog?: boolean; usn?: number }) {
    const res = await noteApi.update(id, data)
    const idx = notes.value.findIndex((n) => n.id === id)
    if (idx !== -1) notes.value[idx] = res.data
    if (currentNote.value?.id === id) currentNote.value = res.data
    return res.data
  }

  async function deleteNote(id: string) {
    await noteApi.delete(id)
    notes.value = notes.value.filter((n) => n.id !== id)
    if (currentNote.value?.id === id) currentNote.value = null
  }

  return { notes, currentNote, currentNotebookId, loading, fetchNotes, fetchNote, createNote, updateNote, deleteNote }
})