<template>
  <div class="admin-page">
    <h2>用户管理</h2>
    <div class="admin-toolbar">
      <el-input v-model="search" placeholder="搜索用户名或邮箱" style="width: 260px;" clearable />
      <el-pagination
        v-model:current-page="page"
        :page-size="pageSize"
        :total="total"
        layout="total, prev, pager, next"
        @current-change="fetchUsers"
      />
    </div>
    <el-table :data="users" v-loading="loading" stripe>
      <el-table-column prop="username" label="用户名" width="150" />
      <el-table-column prop="email" label="邮箱" width="220" />
      <el-table-column prop="role" label="角色" width="100">
        <template #default="{ row }">
          <el-tag :type="row.role === 'admin' ? 'danger' : 'info'" size="small">{{ row.role }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column prop="status" label="状态" width="100">
        <template #default="{ row }">
          <el-tag :type="row.status === 'active' ? 'success' : 'warning'" size="small">{{ row.status }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column prop="created_at" label="注册时间" width="180">
        <template #default="{ row }">
          {{ formatDate(row.created_at) }}
        </template>
      </el-table-column>
      <el-table-column prop="last_usn" label="USN" width="80" />
      <el-table-column label="操作" width="240" fixed="right">
        <template #default="{ row }">
          <el-button size="small" @click="openEdit(row)">编辑</el-button>
          <el-popconfirm title="确定删除此用户？" @confirm="doDelete(row.id)">
            <template #reference>
              <el-button size="small" type="danger">删除</el-button>
            </template>
          </el-popconfirm>
        </template>
      </el-table-column>
    </el-table>

    <el-dialog v-model="showEditDialog" title="编辑用户" width="440px">
      <el-form :model="editForm" label-width="80px">
        <el-form-item label="用户名">
          <el-input :value="editForm.username" disabled />
        </el-form-item>
        <el-form-item label="邮箱">
          <el-input :value="editForm.email" disabled />
        </el-form-item>
        <el-form-item label="角色">
          <el-select v-model="editForm.role">
            <el-option value="admin" label="管理员" />
            <el-option value="user" label="普通用户" />
          </el-select>
        </el-form-item>
        <el-form-item label="状态">
          <el-select v-model="editForm.status">
            <el-option value="active" label="正常" />
            <el-option value="disabled" label="禁用" />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showEditDialog = false">取消</el-button>
        <el-button type="primary" @click="doUpdate" :loading="saving">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { adminApi, type AdminUserRes } from '@/api/admin'

const users = ref<AdminUserRes[]>([])
const loading = ref(false)
const saving = ref(false)
const page = ref(1)
const pageSize = 20
const total = ref(0)
const search = ref('')

const showEditDialog = ref(false)
const editForm = ref({ id: '', username: '', email: '', role: 'user', status: 'active' })

onMounted(() => {
  fetchUsers()
})

async function fetchUsers() {
  loading.value = true
  try {
    const res = await adminApi.listUsers(page.value, pageSize)
    users.value = res.data.users
    total.value = res.data.total
  } catch {
    ElMessage.error('加载用户列表失败')
  } finally {
    loading.value = false
  }
}

function openEdit(row: AdminUserRes) {
  editForm.value = {
    id: row.id,
    username: row.username,
    email: row.email,
    role: row.role,
    status: row.status,
  }
  showEditDialog.value = true
}

async function doUpdate() {
  saving.value = true
  try {
    await adminApi.updateUser(editForm.value.id, {
      role: editForm.value.role,
      status: editForm.value.status,
    })
    ElMessage.success('更新成功')
    showEditDialog.value = false
    fetchUsers()
  } catch {
    ElMessage.error('更新失败')
  } finally {
    saving.value = false
  }
}

async function doDelete(id: string) {
  try {
    await adminApi.deleteUser(id)
    ElMessage.success('已删除')
    fetchUsers()
  } catch {
    ElMessage.error('删除失败')
  }
}

function formatDate(dateStr: string) {
  if (!dateStr) return ''
  const d = new Date(dateStr)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')} ${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`
}
</script>

<style scoped>
.admin-page {
  padding: 24px;
}
.admin-page h2 {
  margin: 0 0 16px 0;
  font-size: 18px;
  font-weight: 600;
}
.admin-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 16px;
}
</style>