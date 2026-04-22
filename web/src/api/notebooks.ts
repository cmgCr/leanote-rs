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