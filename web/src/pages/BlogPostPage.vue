<template>
  <div class="blog-post-page" v-loading="loading">
    <article v-if="post" class="blog-post">
      <header class="post-header">
        <h1>{{ post.title }}</h1>
        <div class="post-meta">
          <span>{{ formatDate(post.created_at) }}</span>
          <span>{{ post.read_num }} 阅读</span>
          <span>{{ post.like_num }} 喜欢</span>
          <el-button size="small" :type="liked ? 'primary' : ''" @click="toggleLike">
            {{ liked ? '已赞' : '赞' }}
          </el-button>
        </div>
      </header>
      <div class="post-content" v-html="post.content"></div>
    </article>

    <section class="comments" v-if="post && settings?.can_comment !== false">
      <h3>评论 ({{ comments.length }})</h3>
      <div class="comment-form">
        <el-input v-model="commentText" placeholder="写一条评论..." :rows="2" type="textarea" />
        <el-button type="primary" size="small" @click="submitComment" :disabled="!commentText.trim()" style="margin-top: 8px;">
          发表评论
        </el-button>
      </div>
      <div v-for="comment in comments" :key="comment.id" class="comment-item">
        <div class="comment-meta">
          <span>{{ comment.user_id.substring(0, 8) }}...</span>
          <span>{{ formatDate(comment.created_at) }}</span>
        </div>
        <div class="comment-content">{{ comment.content }}</div>
      </div>
    </section>

    <div class="back-link">
      <router-link :to="`/blog/${post?.user_id || ''}`">← 返回博客列表</router-link>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import { ElMessage } from 'element-plus'
import { blogApi, type BlogPostRes, type CommentRes, type BlogSettingsRes } from '@/api/blog'

const route = useRoute()
const postId = route.params.id as string
const loading = ref(true)
const post = ref<BlogPostRes | null>(null)
const comments = ref<CommentRes[]>([])
const settings = ref<BlogSettingsRes | null>(null)
const liked = ref(false)
const commentText = ref('')

onMounted(async () => {
  try {
    const postRes = await blogApi.getPost(postId)
    post.value = postRes.data
    const [commentsRes, settingsRes] = await Promise.all([
      blogApi.listComments(postId).catch(() => ({ data: [] })),
      blogApi.getSettings().catch(() => ({ data: null })),
    ])
    comments.value = commentsRes.data
    if (settingsRes.data) settings.value = settingsRes.data
  } catch {
    ElMessage.error('文章不存在')
  } finally {
    loading.value = false
  }
})

async function toggleLike() {
  try {
    const res = await blogApi.toggleLike(postId)
    liked.value = res.data.liked
    if (post.value) {
      post.value.like_num += liked.value ? 1 : -1
    }
  } catch {
    ElMessage.error('操作失败')
  }
}

async function submitComment() {
  if (!commentText.value.trim()) return
  try {
    const res = await blogApi.addComment(postId, commentText.value.trim())
    comments.value.push(res.data)
    commentText.value = ''
    if (post.value) post.value.comment_num++
    ElMessage.success('评论成功')
  } catch {
    ElMessage.error('评论失败')
  }
}

function formatDate(dateStr: string) {
  const d = new Date(dateStr)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')} ${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`
}
</script>

<style scoped>
.blog-post-page {
  max-width: 800px;
  margin: 0 auto;
  padding: 40px 20px;
}
.post-header h1 {
  font-size: 26px;
  font-weight: 600;
  color: #333;
  margin: 0 0 12px 0;
}
.post-meta {
  font-size: 13px;
  color: #999;
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 24px;
}
.post-content {
  line-height: 1.8;
  font-size: 15px;
  color: #333;
}
.post-content :deep(h1) { font-size: 1.8em; margin: 0.5em 0; }
.post-content :deep(h2) { font-size: 1.4em; margin: 0.5em 0; }
.post-content :deep(h3) { font-size: 1.2em; margin: 0.5em 0; }
.post-content :deep(pre) { background: #f5f5f5; padding: 12px; border-radius: 4px; overflow-x: auto; }
.post-content :deep(blockquote) { border-left: 3px solid #ddd; padding-left: 1em; color: #666; margin: 0.5em 0; }
.post-content :deep(img) { max-width: 100%; }
.comments {
  margin-top: 40px;
  border-top: 1px solid #e0e0e0;
  padding-top: 24px;
}
.comments h3 {
  font-size: 16px;
  margin-bottom: 16px;
}
.comment-form {
  margin-bottom: 16px;
}
.comment-item {
  padding: 8px 0;
  border-bottom: 1px solid #f0f0f0;
}
.comment-meta {
  font-size: 12px;
  color: #999;
  display: flex;
  gap: 8px;
}
.comment-content {
  margin-top: 4px;
  font-size: 14px;
  color: #333;
}
.back-link {
  margin-top: 40px;
}
.back-link a {
  color: #409eff;
  text-decoration: none;
}
</style>