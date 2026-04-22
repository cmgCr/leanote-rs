import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { authApi } from '@/api/auth'

export const useAuthStore = defineStore('auth', () => {
  const accessToken = ref(localStorage.getItem('access_token') || '')
  const refreshToken = ref(localStorage.getItem('refresh_token') || '')

  const isLoggedIn = computed(() => !!accessToken.value)

  async function login(email: string, password: string) {
    const res = await authApi.login({ email, password })
    accessToken.value = res.data.access_token
    refreshToken.value = res.data.refresh_token
    localStorage.setItem('access_token', res.data.access_token)
    localStorage.setItem('refresh_token', res.data.refresh_token)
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
      localStorage.removeItem('access_token')
      localStorage.removeItem('refresh_token')
    }
  }

  return { accessToken, refreshToken, isLoggedIn, login, register, logout }
})