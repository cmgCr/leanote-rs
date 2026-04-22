import api from './client'

export interface NoteRes {
  id: string
  notebook_id: string
  title: string
  is_blog: boolean
  is_top: boolean
  usn: number
  tags: string[]
  content?: string
  created_at: string
  updated_at: string
}

export interface ListNotesReq {
  notebook_id?: string
  page?: number
  limit?: number
}

export interface CreateNoteReq {
  notebook_id: string
  title: string
  content?: string
  tags?: string[]
}

export interface UpdateNoteReq {
  title?: string
  content?: string
  notebook_id?: string
  tags?: string[]
  is_blog?: boolean
  is_top?: boolean
  usn?: number
}

export const noteApi = {
  list: (params?: ListNotesReq) => api.get<NoteRes[]>('/notes', { params }),
  get: (id: string) => api.get<NoteRes>(`/notes/${id}`),
  create: (data: CreateNoteReq) => api.post<NoteRes>('/notes', data),
  update: (id: string, data: UpdateNoteReq) => api.put<NoteRes>(`/notes/${id}`, data),
  delete: (id: string) => api.delete(`/notes/${id}`),
}