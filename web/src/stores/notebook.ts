import { defineStore } from 'pinia'
import { ref } from 'vue'
import { notebookApi, type NotebookRes } from '@/api/notebooks'

export const useNotebookStore = defineStore('notebook', () => {
  const notebooks = ref<NotebookRes[]>([])
  const loading = ref(false)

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

  const tree = computed(() => buildTree(notebooks.value))

  return { notebooks, loading, fetchNotebooks, createNotebook, updateNotebook, deleteNotebook, tree }
})

import { computed } from 'vue'

interface TreeNode extends NotebookRes {
  children: TreeNode[]
}

function buildTree(notebooks: NotebookRes[]): TreeNode[] {
  const map = new Map<string, TreeNode>()
  const roots: TreeNode[] = []

  for (const nb of notebooks) {
    if (nb.is_deleted) continue
    map.set(nb.id, { ...nb, children: [] })
  }

  for (const node of map.values()) {
    if (node.parent_id && map.has(node.parent_id)) {
      map.get(node.parent_id)!.children.push(node)
    } else {
      roots.push(node)
    }
  }

  return roots
}