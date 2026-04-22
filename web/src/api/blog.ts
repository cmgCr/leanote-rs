import api from './client'

export interface BlogPostRes {
  id: string
  title: string
  content?: string
  user_id: string
  is_top: boolean
  read_num: number
  like_num: number
  comment_num: number
  created_at: string
  updated_at: string
}

export interface BlogListRes {
  posts: BlogPostRes[]
  total: number
}

export interface CommentRes {
  id: string
  note_id: string
  user_id: string
  content: string
  created_at: string
}

export interface BlogSettingsRes {
  id: string
  title: string
  subtitle: string
  logo: string
  can_comment: boolean
  per_page_size: number
  sort_field: string
  is_asc: boolean
}

export const blogApi = {
  listPosts: (userId: string, page?: number, limit?: number) =>
    api.get<BlogPostRes[]>(`/blog/posts/${userId}`, { params: { page, limit } }),
  getPost: (id: string) => api.get<BlogPostRes>(`/blog/posts/${id}/detail`),
  toggleLike: (id: string) => api.post(`/blog/posts/${id}/like`),
  addComment: (id: string, content: string) => api.post<CommentRes>(`/blog/posts/${id}/comments`, { content }),
  listComments: (id: string, page?: number, limit?: number) =>
    api.get<CommentRes[]>(`/blog/posts/${id}/comments`, { params: { page, limit } }),
  deleteComment: (noteId: string, commentId: string) => api.delete(`/blog/posts/${noteId}/comments/${commentId}`),
  getSettings: () => api.get<BlogSettingsRes>('/blog/settings'),
  updateSettings: (data: Partial<BlogSettingsRes>) => api.put<BlogSettingsRes>('/blog/settings', data),
}