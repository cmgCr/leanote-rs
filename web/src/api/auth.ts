import api from './client'

export interface LoginReq {
  email: string
  password: string
}

export interface RegisterReq {
  email: string
  username: string
  password: string
}

export interface AuthRes {
  access_token: string
  refresh_token: string
  expires_in: number
}

export const authApi = {
  login: (data: LoginReq) => api.post<AuthRes>('/auth/login', data),
  register: (data: RegisterReq) => api.post('/auth/register', data),
  refresh: (refresh_token: string) => api.post<AuthRes>('/auth/refresh', { refresh_token }),
  logout: () => api.post('/auth/logout'),
}