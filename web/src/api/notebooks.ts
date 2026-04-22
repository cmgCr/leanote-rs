import api from './client'

export interface NotebookRes {
  id: string
  title: string
  parent_id: string | null
  seq: number
  is_deleted: boolean
  usn: number
  created_at: string
  updated_at: string
}

export interface CreateNotebookReq {
  title: string
  parent_id?: string | null
}

export interface UpdateNotebookReq {
  title?: string
  parent_id?: string | null
  seq?: number
}

export const notebookApi = {
  list: () => api.get<NotebookRes[]>('/notebooks'),
  create: (data: CreateNotebookReq) => api.post<NotebookRes>('/notebooks', data),
  update: (id: string, data: UpdateNotebookReq) => api.put<NotebookRes>(`/notebooks/${id}`, data),
  delete: (id: string) => api.delete(`/notebooks/${id}`),
}

// Build a tree from flat notebook list
import { computed } from 'vue'

interface TreeNode extends NotebookRes {
  children: TreeNode[]
}

export function buildNotebookTree(notebooks: NotebookRes[]): TreeNode[] {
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