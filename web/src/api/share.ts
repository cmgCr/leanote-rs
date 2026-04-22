import api from './client'

export interface ShareNoteReq {
  note_id: string
  to_email: string
  perm: number
}

export interface ShareNotebookReq {
  notebook_id: string
  to_email: string
  perm: number
}

export interface ShareInfoRes {
  id: string
  note_id: string | null
  notebook_id: string | null
  from_user_id: string
  from_username: string
  perm: number
  created_at: string
}

export interface SharedNoteRes {
  id: string
  title: string
  notebook_id: string
  from_user_id: string
  from_username: string
  perm: number
  updated_at: string
}

export interface SharedNotebookRes {
  id: string
  title: string
  parent_id: string | null
  from_user_id: string
  from_username: string
  perm: number
  created_at: string
}

export const shareApi = {
  shareNote: (data: ShareNoteReq) => api.post<ShareInfoRes>('/share/notes', data),
  listSharedNotes: () => api.get<SharedNoteRes[]>('/share/notes'),
  getSharedNote: (id: string) => api.get(`/share/notes/${id}`),
  deleteShare: (id: string) => api.delete(`/share/notes/${id}`),
  shareNotebook: (data: ShareNotebookReq) => api.post<ShareInfoRes>('/share/notebooks', data),
  listSharedNotebooks: () => api.get<SharedNotebookRes[]>('/share/notebooks'),
  listNotebookShareUsers: (notebookId: string) => api.get<ShareInfoRes[]>(`/share/notebooks/${notebookId}/users`),
  updateNotebookSharePerm: (shareId: string, perm: number) => api.put(`/share/notebooks/${shareId}/perm`, { perm }),
  deleteNotebookShare: (shareId: string) => api.delete(`/share/notebooks/${shareId}`),
  copySharedNote: (noteId: string, notebookId: string, fromUserId: string) =>
    api.post('/share/notes/copy', { note_id: noteId, notebook_id: notebookId, from_user_id: fromUserId }),
}