import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { notebookApi, buildNotebookTree, type NotebookRes } from '@/api/notebooks'

export interface TreeNode extends NotebookRes {
  children: TreeNode[]
}

export const useNotebookStore = defineStore('notebook', () => {
  const notebooks = ref<NotebookRes[]>([])
  const loading = ref(false)

  const tree = computed(() => buildNotebookTree(notebooks.value))

  async function fetchNotebooks() {
    loading.value = true
    try {
      const res = await notebookApi.list()
      notebooks.value = res.data
    } finally {
      loading.value = false
    }
  }

  async function createNotebook(title: string, parentId: string | null = null) {
    const res = await notebookApi.create({ title, parent_id: parentId })
    notebooks.value.push(res.data)
    return res.data
  }

  async function updateNotebook(id: string, data: { title?: string; parent_id?: string | null; seq?: number }) {
    const res = await notebookApi.update(id, data)
    const idx = notebooks.value.findIndex((n) => n.id === id)
    if (idx !== -1) notebooks.value[idx] = res.data
    return res.data
  }

  async function deleteNotebook(id: string) {
    await notebookApi.delete(id)
    notebooks.value = notebooks.value.filter((n) => n.id !== id)
  }

  return { notebooks, loading, tree, fetchNotebooks, createNotebook, updateNotebook, deleteNotebook }
})