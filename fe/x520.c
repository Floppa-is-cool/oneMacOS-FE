// SPDX-License-Identifier: MIT
// One-shot probe. No modesets, DRM master requests, input grabs or sysfs writes.
#define VK_USE_PLATFORM_ANDROID_KHR
#include <android/hardware_buffer.h>
#include <dlfcn.h>
#include <drm/drm.h>
#include <fcntl.h>
#include <inttypes.h>
#include <poll.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <unistd.h>
#include <vulkan/vulkan.h>

#define CHECK(x)                                                                                             \
    do {                                                                                                     \
        if (!(x)) {                                                                                          \
            fprintf(stderr, "FE refused at %d: %s\n", __LINE__, #x);                                         \
            exit(2);                                                                                         \
        }                                                                                                    \
    } while (0)
#define VK(x)                                                                                                \
    do {                                                                                                     \
        VkResult r_ = (x);                                                                                   \
        if (r_ != VK_SUCCESS) {                                                                              \
            fprintf(stderr, "FE Vulkan %d at %d: %s\n", r_, __LINE__, #x);                                   \
            exit(2);                                                                                         \
        }                                                                                                    \
    } while (0)
#define LOAD(name)                                                                                           \
    PFN_##name name = (PFN_##name)vkGetDeviceProcAddr(dev, #name);                                           \
    CHECK(name)
enum { W = 2304, H = 1440 };

// Read cached modes only. Supplying a mode slot avoids forcing a connector probe.
static int panel(int fd) {
    uint32_t ids[32];
    struct drm_mode_card_res res = {.count_connectors = 32, .connector_id_ptr = (uintptr_t)ids};
    if (ioctl(fd, DRM_IOCTL_MODE_GETRESOURCES, &res) || res.count_connectors > 32)
        return 0;
    for (uint32_t i = 0; i < res.count_connectors; i++) {
        struct drm_mode_modeinfo modes[128];
        struct drm_mode_get_connector c = {
            .connector_id = ids[i], .count_modes = 128, .modes_ptr = (uintptr_t)modes};
        if (ioctl(fd, DRM_IOCTL_MODE_GETCONNECTOR, &c) || c.connection != 1 ||
            c.connector_type != DRM_MODE_CONNECTOR_DSI || c.count_modes > 128)
            continue;
        for (uint32_t j = 0; j < c.count_modes; j++) {
            struct drm_mode_modeinfo m = modes[j];
            uint32_t total = (uint32_t)m.htotal * m.vtotal;
            uint32_t hz = m.vrefresh;
            if (!hz && total)
                hz = ((uint64_t)m.clock * 1000 + total / 2) / total;
            printf("DSI %u %ux%u @%u Hz\n", ids[i], m.hdisplay, m.vdisplay, hz);
            if (hz == 90 && ((m.hdisplay == W && m.vdisplay == H) || (m.hdisplay == H && m.vdisplay == W)))
                return 1;
        }
    }
    return 0;
}
static int display_fd(void) {
    int dpu = -1, sgpu = 0;
    for (int i = 0; i < 16; i++) {
        char path[40], driver[64] = {0};
        snprintf(path, sizeof path, "/dev/dri/card%d", i);
        int fd = open(path, O_RDONLY | O_CLOEXEC);
        if (fd < 0)
            continue;
        struct drm_version v = {.name = driver, .name_len = sizeof driver - 1};
        if (!ioctl(fd, DRM_IOCTL_VERSION, &v)) {
            printf("%s %s\n", path, driver);
            if (!strcmp(driver, "sgpu") || !strcmp(driver, "amdgpu"))
                sgpu = 1;
            if (dpu < 0 && !strncmp(driver, "exynos", 6) && panel(fd)) {
                dpu = fd;
                continue;
            }
        }
        close(fd);
    }
    CHECK(sgpu && dpu >= 0);
    return dpu;
}

// Match the native_handle_t prefix used by ikernel-gpuhost. Import once and release.
// No framebuffer registration, page flip or presentation is attempted.
static void prime(int fd, AHardwareBuffer *b) {
    struct handle {
        int version, nfds, nints, data[];
    };
    const struct handle *(*get_handle)(const AHardwareBuffer *) =
        dlsym(RTLD_DEFAULT, "AHardwareBuffer_getNativeHandle");
    CHECK(get_handle);
    const struct handle *h = get_handle(b);
    CHECK(h && h->nfds > 0);
    struct drm_prime_handle p = {.fd = h->data[0]};
    CHECK(ioctl(fd, DRM_IOCTL_PRIME_FD_TO_HANDLE, &p) == 0);
    struct drm_gem_close gem = {.handle = p.handle};
    CHECK(ioctl(fd, DRM_IOCTL_GEM_CLOSE, &gem) == 0);
    puts("Exynos PRIME import OK");
}

int main(void) {
    setbuf(stdout, NULL);
    VkApplicationInfo app = {.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO,
                             .pApplicationName = "OneMacOS-FE",
                             .apiVersion = VK_API_VERSION_1_3};
    VkInstanceCreateInfo ci = {.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO, .pApplicationInfo = &app};
    VkInstance inst;
    VK(vkCreateInstance(&ci, NULL, &inst));
    uint32_t count = 8;
    VkPhysicalDevice gpus[8];
    VK(vkEnumeratePhysicalDevices(inst, &count, gpus));
    CHECK(count == 1);
    VkPhysicalDevice gpu = gpus[0];
    VkPhysicalDeviceDriverProperties driver = {.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRIVER_PROPERTIES};
    VkPhysicalDeviceProperties2 props = {.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2,
                                         .pNext = &driver};
    vkGetPhysicalDeviceProperties2(gpu, &props);
    VkPhysicalDeviceProperties p = props.properties;
    printf("%s Vulkan %u.%u.%u vendor=%x driver=%s %s (%u) workgroup=%u\n", p.deviceName,
           VK_VERSION_MAJOR(p.apiVersion), VK_VERSION_MINOR(p.apiVersion), VK_VERSION_PATCH(p.apiVersion),
           p.vendorID, driver.driverName, driver.driverInfo, driver.driverID,
           p.limits.maxComputeWorkGroupInvocations);
    CHECK(p.deviceType == VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU && p.apiVersion >= VK_API_VERSION_1_3);
    CHECK(strstr(p.deviceName, "Xclipse 540") && !strstr(p.deviceName, "5400"));
    CHECK(driver.driverID == VK_DRIVER_ID_SAMSUNG_PROPRIETARY ||
          driver.driverID == VK_DRIVER_ID_AMD_PROPRIETARY);
    VkPhysicalDeviceVulkan13Features f = {.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES};
    VkPhysicalDeviceFeatures2 features = {.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2, .pNext = &f};
    vkGetPhysicalDeviceFeatures2(gpu, &features);
    CHECK(f.dynamicRendering && features.features.shaderInt64);
    VkQueueFamilyProperties families[32];
    uint32_t n = 32, q = 0;
    vkGetPhysicalDeviceQueueFamilyProperties(gpu, &n, families);
    while (q < n && !(families[q].queueFlags & VK_QUEUE_GRAPHICS_BIT))
        q++;
    CHECK(q < n);
    float priority = 1;
    VkDeviceQueueCreateInfo queueInfo = {.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,
                                         .queueFamilyIndex = q,
                                         .queueCount = 1,
                                         .pQueuePriorities = &priority};
    const char *extensions[] = {VK_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_EXTENSION_NAME,
                                VK_EXT_QUEUE_FAMILY_FOREIGN_EXTENSION_NAME,
                                VK_KHR_EXTERNAL_SEMAPHORE_FD_EXTENSION_NAME};
    f = (VkPhysicalDeviceVulkan13Features){.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES,
                                           .dynamicRendering = VK_TRUE};
    VkDeviceCreateInfo deviceInfo = {.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,
                                     .pNext = &f,
                                     .queueCreateInfoCount = 1,
                                     .pQueueCreateInfos = &queueInfo,
                                     .enabledExtensionCount = 3,
                                     .ppEnabledExtensionNames = extensions};
    VkDevice dev;
    VK(vkCreateDevice(gpu, &deviceInfo, NULL, &dev));
    LOAD(vkGetAndroidHardwareBufferPropertiesANDROID);
    LOAD(vkGetSemaphoreFdKHR);
    LOAD(vkCmdBeginRendering);
    LOAD(vkCmdEndRendering);
    VkQueue queue;
    vkGetDeviceQueue(dev, q, 0, &queue);

    AHardwareBuffer_Desc desc = {
        .width = W,
        .height = H,
        .layers = 1,
        .format = AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
        .usage = AHARDWAREBUFFER_USAGE_CPU_READ_RARELY | AHARDWAREBUFFER_USAGE_GPU_COLOR_OUTPUT |
                 AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE | AHARDWAREBUFFER_USAGE_COMPOSER_OVERLAY};
    AHardwareBuffer *b;
    CHECK(!AHardwareBuffer_allocate(&desc, &b));
    AHardwareBuffer_describe(b, &desc);
    CHECK(desc.stride >= W);
    VkAndroidHardwareBufferFormatPropertiesANDROID fmt = {
        .sType = VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_ANDROID};
    VkAndroidHardwareBufferPropertiesANDROID mem = {
        .sType = VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_PROPERTIES_ANDROID, .pNext = &fmt};
    VK(vkGetAndroidHardwareBufferPropertiesANDROID(dev, b, &mem));
    CHECK(fmt.format == VK_FORMAT_R8G8B8A8_UNORM &&
          (fmt.formatFeatures & VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BIT) && mem.memoryTypeBits);
    printf("AHB RGBA8888 / DRM ABGR8888 stride=%u pixels, allocation=%" PRIu64 "\n", desc.stride,
           mem.allocationSize);
    VkExternalMemoryImageCreateInfo ext = {
        .sType = VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO,
        .handleTypes = VK_EXTERNAL_MEMORY_HANDLE_TYPE_ANDROID_HARDWARE_BUFFER_BIT_ANDROID};
    VkImageCreateInfo ic = {.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO,
                            .pNext = &ext,
                            .imageType = VK_IMAGE_TYPE_2D,
                            .format = fmt.format,
                            .extent = {W, H, 1},
                            .mipLevels = 1,
                            .arrayLayers = 1,
                            .samples = VK_SAMPLE_COUNT_1_BIT,
                            .tiling = VK_IMAGE_TILING_OPTIMAL,
                            .usage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT | VK_IMAGE_USAGE_SAMPLED_BIT};
    VkImage img;
    VK(vkCreateImage(dev, &ic, NULL, &img));
    VkImportAndroidHardwareBufferInfoANDROID imp = {
        .sType = VK_STRUCTURE_TYPE_IMPORT_ANDROID_HARDWARE_BUFFER_INFO_ANDROID, .buffer = b};
    VkMemoryDedicatedAllocateInfo dedicated = {
        .sType = VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO, .pNext = &imp, .image = img};
    VkMemoryAllocateInfo alloc = {.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
                                  .pNext = &dedicated,
                                  .allocationSize = mem.allocationSize,
                                  .memoryTypeIndex = __builtin_ctz(mem.memoryTypeBits)};
    VkDeviceMemory memory;
    VK(vkAllocateMemory(dev, &alloc, NULL, &memory));
    VK(vkBindImageMemory(dev, img, memory, 0));
    VkImageSubresourceRange range = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1};
    VkImageViewCreateInfo vc = {.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO,
                                .image = img,
                                .viewType = VK_IMAGE_VIEW_TYPE_2D,
                                .format = fmt.format,
                                .subresourceRange = range};
    VkImageView view;
    VK(vkCreateImageView(dev, &vc, NULL, &view));
    VkCommandPoolCreateInfo pc = {.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO, .queueFamilyIndex = q};
    VkCommandPool pool;
    VK(vkCreateCommandPool(dev, &pc, NULL, &pool));
    VkCommandBufferAllocateInfo ac = {.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,
                                      .commandPool = pool,
                                      .commandBufferCount = 1};
    VkCommandBuffer cmd;
    VK(vkAllocateCommandBuffers(dev, &ac, &cmd));
    VkCommandBufferBeginInfo begin = {.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO};
    VK(vkBeginCommandBuffer(cmd, &begin));
    VkImageMemoryBarrier bar = {.sType = VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,
                                .dstAccessMask = VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
                                .oldLayout = VK_IMAGE_LAYOUT_UNDEFINED,
                                .newLayout = VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
                                .srcQueueFamilyIndex = VK_QUEUE_FAMILY_FOREIGN_EXT,
                                .dstQueueFamilyIndex = q,
                                .image = img,
                                .subresourceRange = range};
    vkCmdPipelineBarrier(cmd, VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
                         VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, 0, 0, NULL, 0, NULL, 1, &bar);
    VkRenderingAttachmentInfo color = {.sType = VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO,
                                       .imageView = view,
                                       .imageLayout = bar.newLayout,
                                       .loadOp = VK_ATTACHMENT_LOAD_OP_DONT_CARE,
                                       .storeOp = VK_ATTACHMENT_STORE_OP_STORE};
    VkRenderingInfo rendering = {.sType = VK_STRUCTURE_TYPE_RENDERING_INFO,
                                 .renderArea = {{0, 0}, {W, H}},
                                 .layerCount = 1,
                                 .colorAttachmentCount = 1,
                                 .pColorAttachments = &color};
    vkCmdBeginRendering(cmd, &rendering);
    const uint8_t expected[4][4] = {{255, 0, 0, 255}, {0, 255, 0, 255}, {0, 0, 255, 255}, {255, 255, 0, 255}};
    for (int i = 0; i < 4; i++) {
        VkClearAttachment a = {.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT};
        for (int j = 0; j < 4; j++)
            a.clearValue.color.float32[j] = expected[i][j] / 255.f;
        VkClearRect rect = {.rect = {{(i % 2) * W / 2, (i / 2) * H / 2}, {W / 2, H / 2}}, .layerCount = 1};
        vkCmdClearAttachments(cmd, 1, &a, 1, &rect);
    }
    vkCmdEndRendering(cmd);
    bar.srcAccessMask = bar.dstAccessMask;
    bar.dstAccessMask = 0;
    bar.oldLayout = bar.newLayout;
    bar.newLayout = VK_IMAGE_LAYOUT_GENERAL;
    bar.srcQueueFamilyIndex = q;
    bar.dstQueueFamilyIndex = VK_QUEUE_FAMILY_FOREIGN_EXT;
    vkCmdPipelineBarrier(cmd, VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT,
                         VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, 0, 0, NULL, 0, NULL, 1, &bar);
    VK(vkEndCommandBuffer(cmd));
    VkExportSemaphoreCreateInfo export = {.sType = VK_STRUCTURE_TYPE_EXPORT_SEMAPHORE_CREATE_INFO,
                                          .handleTypes = VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_SYNC_FD_BIT};
    VkSemaphoreCreateInfo sc = {.sType = VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO, .pNext = &export};
    VkSemaphore sem;
    VK(vkCreateSemaphore(dev, &sc, NULL, &sem));
    VkSubmitInfo submit = {.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO,
                           .commandBufferCount = 1,
                           .pCommandBuffers = &cmd,
                           .signalSemaphoreCount = 1,
                           .pSignalSemaphores = &sem};
    VK(vkQueueSubmit(queue, 1, &submit, VK_NULL_HANDLE));
    VkSemaphoreGetFdInfoKHR get = {.sType = VK_STRUCTURE_TYPE_SEMAPHORE_GET_FD_INFO_KHR,
                                   .semaphore = sem,
                                   .handleType = VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_SYNC_FD_BIT};
    int sync;
    VK(vkGetSemaphoreFdKHR(dev, &get, &sync));
    if (sync >= 0) {
        struct pollfd fence = {.fd = sync, .events = POLLIN};
        CHECK(poll(&fence, 1, 5000) == 1 && fence.revents == POLLIN);
        close(sync);
    }
    void *pixels = NULL;
    CHECK(!AHardwareBuffer_lock(b, AHARDWAREBUFFER_USAGE_CPU_READ_RARELY, -1, NULL, &pixels) && pixels);
    const int xs[] = {0, W / 4, W / 2 - 1, W / 2, 3 * W / 4, W - 1},
              ys[] = {0, H / 4, H / 2 - 1, H / 2, 3 * H / 4, H - 1};
    for (int i = 0; i < 6; i++)
        for (int j = 0; j < 6; j++) {
            int quadrant = (xs[i] >= W / 2) + 2 * (ys[j] >= H / 2);
            CHECK(!memcmp((uint8_t *)pixels + 4 * ((size_t)ys[j] * desc.stride + xs[i]), expected[quadrant],
                          4));
        }
    CHECK(!AHardwareBuffer_unlock(b, NULL));
    puts("RGBA quadrants 36/36 and SYNC_FD OK");
    int fd = display_fd();
    prime(fd, b);
    close(fd);
    VK(vkDeviceWaitIdle(dev));
    vkDestroySemaphore(dev, sem, NULL);
    vkDestroyCommandPool(dev, pool, NULL);
    vkDestroyImageView(dev, view, NULL);
    vkDestroyImage(dev, img, NULL);
    vkFreeMemory(dev, memory, NULL);
    AHardwareBuffer_release(b);
    vkDestroyDevice(dev, NULL);
    vkDestroyInstance(inst, NULL);
    puts("FE Vulkan probe OK");
}
