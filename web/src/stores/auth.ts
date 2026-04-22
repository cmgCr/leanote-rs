import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { authApi } from '@/api/auth'
import api from '@/api/client'

export const useAuthStore = defineStore('auth', () => {
  const accessToken = ref(localStorage.getItem('access_token') || '')
  const refreshToken = ref(localStorage.getItem('refresh_token') || '')
  const userRole = ref(localStorage.getItem('user_role') || '')

  const isLoggedIn = computed(() => !!accessToken.value)
  const isAdmin = computed(() => userRole.value === 'admin')

  async function login(email: string, password: string) {
    const res = await authApi.login({ email, password })
    accessToken.value = res.data.access_token
    refreshToken.value = res.data.refresh_token
    localStorage.setItem('access_token', res.data.access_token)
    localStorage.setItem('refresh_token', res.data.refresh_token)
    try {
      const meRes = await api.get<{ role: string }>('/users/me')
      userRole.value = meRes.data.role
      localStorage.setItem('user_role', meRes.data.role)
    } catch { /* non-critical */ }
  }

  async function register(email: string, username: string, password: string) {
    await authApi.register({ email, username, password })
  }

  async function logout() {
    try {
      await authApi.logout()
    } finally {
      accessToken.value = ''
      refreshToken.value = ''
      userRole.value = ''
      localStorage.removeItem('access_token')
      localStorage.removeItem('refresh_token')
      localStorage.removeItem('user_role')
    }
  }

  return { accessToken, refreshToken, userRole, isLoggedIn, isAdmin, login, register, logout }
})