import api from './client'

export interface AdminUserRes {
  id: string
  username: string
  email: string
  logo: string
  role: string
  status: string
  last_usn: number
  created_at: string
}

export interface ListUsersRes {
  users: AdminUserRes[]
  total: number
  page: number
  limit: number
}

export const adminApi = {
  listUsers: (page?: number, limit?: number) =>
    api.get<ListUsersRes>('/admin/users', { params: { page, limit } }),
  getUser: (id: string) => api.get<AdminUserRes>(`/admin/users/${id}`),
  updateUser: (id: string, data: { role?: string; status?: string }) =>
    api.put<AdminUserRes>(`/admin/users/${id}`, data),
  deleteUser: (id: string) => api.delete(`/admin/users/${id}`),
}