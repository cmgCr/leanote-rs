<template>
  <div class="blog-page">
    <header class="blog-header">
      <h1>{{ settings?.title || 'Blog' }}</h1>
      <p v-if="settings?.subtitle" class="blog-subtitle">{{ settings.subtitle }}</p>
      <div class="blog-meta" v-if="isOwner">
        <el-button size="small" @click="$router.push('/')">返回编辑</el-button>
        <el-button size="small" @click="showSettings = true">博客设置</el-button>
      </div>
    </header>

    <div class="blog-posts" v-loading="loading">
      <div v-for="post in posts" :key="post.id" class="blog-post-card" @click="viewPost(post.id)">
        <h2 class="post-title">{{ post.title }}</h2>
        <div class="post-meta">
          <span>{{ formatDate(post.created_at) }}</span>
          <span>{{ post.read_num }} 阅读</span>
          <span>{{ post.like_num }} 喜欢</span>
          <span v-if="post.is_top" class="top-tag">置顶</span>
        </div>
      </div>
      <div v-if="posts.length === 0 && !loading" class="empty-blog">
        暂无博客文章
      </div>
    </div>

    <el-dialog v-model="showSettings" title="博客设置" width="500px">
      <el-form :model="settingsForm" label-width="80px">
        <el-form-item label="标题">
          <el-input v-model="settingsForm.title" />
        </el-form-item>
        <el-form-item label="副标题">
          <el-input v-model="settingsForm.subtitle" />
        </el-form-item>
        <el-form-item label="允许评论">
          <el-switch v-model="settingsForm.can_comment" />
        </el-form-item>
        <el-form-item label="每页文章数">
          <el-input-number v-model="settingsForm.per_page_size" :min="1" :max="100" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showSettings = false">取消</el-button>
        <el-button type="primary" @click="saveSettings" :loading="saving">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { ElMessage } from 'element-plus'
import { blogApi, type BlogPostRes, type BlogSettingsRes } from '@/api/blog'

const props = defineProps<{ userId?: string }>()
const loading = ref(false)
const posts = ref<BlogPostRes[]>([])
const settings = ref<BlogSettingsRes | null>(null)
const showSettings = ref(false)
const saving = ref(false)
const settingsForm = ref({ title: '', subtitle: '', can_comment: true, per_page_size: 10, sort_field: 'PublicTime', is_asc: false })

const isOwner = computed(() => !props.userId)

onMounted(async () => {
  const uid = props.userId || ''
  if (!uid) return
  loading.value = true
  try {
    const [postsRes, settingsRes] = await Promise.all([
      blogApi.listPosts(uid),
      blogApi.getSettings().catch(() => ({ data: null })),
    ])
    posts.value = postsRes.data
    if (settingsRes.data) {
      settings.value = settingsRes.data
      settingsForm.value = {
        title: settingsRes.data.title,
        subtitle: settingsRes.data.subtitle,
        can_comment: settingsRes.data.can_comment,
        per_page_size: settingsRes.data.per_page_size,
        sort_field: settingsRes.data.sort_field,
        is_asc: settingsRes.data.is_asc,
      }
    }
  } finally {
    loading.value = false
  }
})

async function saveSettings() {
  saving.value = true
  try {
    const res = await blogApi.updateSettings(settingsForm.value)
    settings.value = res.data
    showSettings.value = false
    ElMessage.success('设置已保存')
  } catch {
    ElMessage.error('保存失败')
  } finally {
    saving.value = false
  }
}

function viewPost(id: string) {
  window.open(`/blog/post/${id}`, '_blank')
}

function formatDate(dateStr: string) {
  const d = new Date(dateStr)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
}
</script>

<style scoped>
.blog-page {
  max-width: 800px;
  margin: 0 auto;
  padding: 40px 20px;
}
.blog-header {
  text-align: center;
  margin-bottom: 40px;
  padding-bottom: 20px;
  border-bottom: 2px solid #e0e0e0;
}
.blog-header h1 {
  font-size: 28px;
  font-weight: 600;
  color: #333;
  margin: 0 0 8px 0;
}
.blog-subtitle {
  color: #666;
  font-size: 14px;
  margin: 0 0 16px 0;
}
.blog-meta {
  display: flex;
  justify-content: center;
  gap: 8px;
}
.blog-post-card {
  padding: 20px;
  margin-bottom: 16px;
  border-radius: 6px;
  background: #fff;
  border: 1px solid #e8e8e8;
  cursor: pointer;
  transition: box-shadow 0.2s;
}
.blog-post-card:hover {
  box-shadow: 0 2px 8px rgba(0,0,0,0.08);
}
.post-title {
  font-size: 18px;
  font-weight: 500;
  color: #333;
  margin: 0 0 8px 0;
}
.post-meta {
  font-size: 13px;
  color: #999;
  display: flex;
  gap: 12px;
}
.top-tag {
  color: #409eff;
  font-size: 12px;
}
.empty-blog {
  text-align: center;
  color: #999;
  padding: 60px 0;
}
</style>