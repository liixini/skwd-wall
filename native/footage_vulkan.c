#include <stdint.h>
#include <string.h>

#include <libavutil/buffer.h>
#include <libavutil/error.h>
#include <libavutil/frame.h>
#include <libavutil/hwcontext.h>
#include <libavutil/hwcontext_vulkan.h>
#include <libavutil/mem.h>

#define SKWD_SAMPLED_FLAGS (VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT | VK_IMAGE_CREATE_EXTENDED_USAGE_BIT)

typedef int (*SkwdWrap)(void *opaque, const AVFrame *frame, int width, int height);
typedef void (*SkwdRelease)(void *opaque);

typedef struct SkwdPool {
    AVBufferRef *source;
    SkwdWrap wrap;
    SkwdRelease release;
    void *opaque;
    void (*inner_free)(AVHWFramesContext *);
    void *inner_opaque;
} SkwdPool;

void skwd_footage_sampled(AVBufferRef *frames_ref) {
    AVHWFramesContext *frames = (AVHWFramesContext *)frames_ref->data;
    AVVulkanFramesContext *vulkan = frames->hwctx;
    vulkan->img_flags = SKWD_SAMPLED_FLAGS;
}

static AVBufferRef *pool_alloc(void *opaque, size_t size) {
    (void)size;
    SkwdPool *pool = opaque;
    AVHWFramesContext *source = (AVHWFramesContext *)pool->source->data;
    AVFrame *frame = av_frame_alloc();
    if (!frame) {
        return NULL;
    }
    AVBufferRef *buffer = NULL;
    if (av_hwframe_get_buffer(pool->source, frame, 0) >= 0 &&
        pool->wrap(pool->opaque, frame, source->width, source->height)) {
        buffer = frame->buf[0];
        frame->buf[0] = NULL;
    }
    av_frame_free(&frame);
    return buffer;
}

static void pool_free(AVHWFramesContext *frames) {
    SkwdPool *pool = frames->user_opaque;
    void (*inner)(AVHWFramesContext *) = pool->inner_free;
    pool->release(pool->opaque);
    av_buffer_pool_uninit(&frames->pool);
    av_buffer_unref(&pool->source);
    frames->user_opaque = pool->inner_opaque;
    av_free(pool);
    if (inner) {
        inner(frames);
    }
}

int skwd_footage_borrow(AVBufferRef *frames_ref, SkwdWrap wrap, SkwdRelease release,
                        void *opaque) {
    AVHWFramesContext *frames = (AVHWFramesContext *)frames_ref->data;
    AVVulkanFramesContext *vulkan = frames->hwctx;
    skwd_footage_sampled(frames_ref);
    AVBufferRef *source_ref = av_hwframe_ctx_alloc(frames->device_ref);
    if (!source_ref) {
        return AVERROR(ENOMEM);
    }
    AVHWFramesContext *source = (AVHWFramesContext *)source_ref->data;
    AVVulkanFramesContext *borrowed = source->hwctx;
    source->format = frames->format;
    source->sw_format = frames->sw_format;
    source->width = frames->width;
    source->height = frames->height;
    source->initial_pool_size = frames->initial_pool_size;
    borrowed->tiling = vulkan->tiling;
    borrowed->usage = vulkan->usage;
    borrowed->create_pnext = vulkan->create_pnext;
    memcpy(borrowed->alloc_pnext, vulkan->alloc_pnext, sizeof(borrowed->alloc_pnext));
    borrowed->flags = vulkan->flags;
    borrowed->img_flags = vulkan->img_flags;
    memcpy(borrowed->format, vulkan->format, sizeof(borrowed->format));
    borrowed->nb_layers = vulkan->nb_layers;
    int code = av_hwframe_ctx_init(source_ref);
    if (code < 0) {
        av_buffer_unref(&source_ref);
        return code;
    }
    SkwdPool *pool = av_mallocz(sizeof(*pool));
    if (!pool) {
        av_buffer_unref(&source_ref);
        return AVERROR(ENOMEM);
    }
    frames->pool = av_buffer_pool_init2(sizeof(AVVkFrame), pool, pool_alloc, NULL);
    if (!frames->pool) {
        av_free(pool);
        av_buffer_unref(&source_ref);
        return AVERROR(ENOMEM);
    }
    pool->source = source_ref;
    pool->wrap = wrap;
    pool->release = release;
    pool->opaque = opaque;
    pool->inner_free = frames->free;
    pool->inner_opaque = frames->user_opaque;
    frames->free = pool_free;
    frames->user_opaque = pool;
    return 0;
}

int32_t skwd_footage_format(const AVBufferRef *frames_ref) {
    const AVHWFramesContext *frames = (const AVHWFramesContext *)frames_ref->data;
    const AVVulkanFramesContext *vulkan = frames->hwctx;
    return frames->sw_format == AV_PIX_FMT_NV12 ? (int32_t)vulkan->format[0] : 0;
}

void *skwd_footage_owner(const AVFrame *frame) {
    if (!frame || !frame->hw_frames_ctx || !frame->data[0]) {
        return NULL;
    }
    const AVHWFramesContext *frames = (const AVHWFramesContext *)frame->hw_frames_ctx->data;
    if (frames->free != pool_free) {
        return NULL;
    }
    return ((const SkwdPool *)frames->user_opaque)->opaque;
}
