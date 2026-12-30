# Patches

The Mac build applies the series in `patches/<project>/`. The guest
build applies the kernel patches in `guest/kernel/`. Each row lists the
base version you need to reproduce the build. For the earlier libkrun
1.19 review, see [the 0.2.0 notes](patch-review.md).

| Project | Base | Patches | Applied by |
|---|---|---|---|
| [libkrun](#libkrun) | v2.0.0 at `3501004` | 12 | `vendor/build.sh`, with `git am` |
| [virglrenderer](#virglrenderer) | `main` at `b3a13ac` | 3 | `vendor/build.sh`, with `git am` |
| [Mesa](#mesa-kosmickrisp) | `mesa-26.3.1` | 13 | `vendor/build.sh`, with `git apply` |
| [Linux](#linux-kernel) | Arch Linux ARM's `linux-aarch64` 7.3.8 | 7 | `guest/kernel/PKGBUILD` |

## libkrun

The build uses `--no-default-features --features ffi,blk,net,gpu-virglrenderer,input,snd` against the virglrenderer build described below.

### Active series

| Patch | Purpose |
|---|---|
| `0010` Power button | The shutdown button sends `KEY_POWER` and not `KEY_RESTART`, so a guest that is asked to shut down powers off. |
| `0011` macOS wait timeouts | Honors the requested event wait timeout so periodic stream checks can wake when due. |
| `0012` Core Audio | Carries the virtio-snd device and macOS Core Audio backend. Playback uses the default output; capture opens the default input only while recording and permitted. Streams recover from route changes, stalled callbacks and late buffers; malformed control messages return `BAD_MSG` without aborting the VMM. |
| `0013` Input wait | Waits for input events instead of polling, so an idle input device does not wake periodically. |
| `0014` Display hot-plug | Re-queries the v2 display context on a wake pipe and notifies the guest when a connector, mode, refresh rate or physical size changes. Reuses libkrun's display information writer and EDID generation. |
| `0015` Linear blob scanout | Handles `SET_SCANOUT_BLOB` on macOS through the v2 display import callbacks. The display backend maps the renderer's shared descriptor and blits into IOSurfaces with Metal, without a CPU pixel copy. |
| `0016` Cursor plane | Services the virtio-gpu cursor queue and passes the cursor image, hotspot and position to the display backend through optional v2 display context callbacks. Supports 2D and packed 128×128 blob cursors, hides the cursor for resource 0, and preserves the command response when the global fence timeline is unavailable. Errors on per-context rings still reach the guest after patch 0017. |
| `0017` Present fence | Optional display context callbacks report whether a presented frame is still pending and which outputs have shown it. A fenced flush holds its response until every mirrored output completes. A newer flush supersedes held frames. |
| `0018` Network proxy recovery | Opens a unixgram proxy backend unconnected if the proxy is not started yet, reconnects at most once a second after the proxy exits, resends the vfkit handshake (holding frames until it succeeds), and completes descriptors for frames that cannot be sent so the guest transmit queue keeps moving. |
| `0019` Guest RAM accounting | Allocates guest RAM and reclaimed replacement blocks with `hv_vm_allocate` and maps them at the existing `GuestMemoryMmap` addresses via a shared Mach remap, so pages touched through host and guest maps are charged once. Firmware and SHM mappings are left alone. Adapted from thorinf's Steamac patch under Apache-2.0; `tests/guest-ram.sh` includes the signed footprint test. |
| `0020` macOS file caching | Implements `CachePolicy::KeepUnchanged` on macOS using per-inode size/change stamps, returns `ENOSYS` from macOS flush so the guest stops retrying it (fsync unchanged), and validates FUSE Linux read-only flags before translation. Fixed-owner caching uses the v2 `LinuxSimplifiedFixedOwner` API. |
| `0021` Live share replacement | Holds one dispatch/replacement lock per non-DAX simplified Mac share, treats an offline share as `ENODEV`, requires the guest's `DESTROY` before replacement, keeps the effective backend across reset, releases unlinked inode descriptors when servers drop, and adds `krun_change_share` with the fixed owner and caching policy used by static shares. |

The Core Audio attachment pattern is adapted from [Steamac v1.12.1 patch 0009](https://github.com/fxgl/steamac/blob/v1.12.1/host/libkrun/patches/0009-virtio-snd-macos-CoreAudio-backend-and-runtime-audio-API.patch), Apache-2.0 (Copyright 2026 FX GAMES FZ LLC and patch authors; that patch credits KohutYan, lex and Slosh). Underlay does not use the Steamac streaming tap, mixer controls or multichannel extensions. `tests/audio.sh` checks state and timeout handling without opening the microphone; audible output and real capture still need a physical check.

### Renderer flags

Rutabaga enables the following virglrenderer flags.

```
VIRGLRENDERER_VENUS | VIRGLRENDERER_NO_VIRGL | VIRGLRENDERER_RENDER_SERVER |
VIRGLRENDERER_THREAD_SYNC | VIRGLRENDERER_USE_ASYNC_FENCE_CB
```

`THREAD_SYNC` is required. Without it, upstream creates neither a fence
eventfd nor a sync thread, and the guest waits on fences indefinitely.

## virglrenderer

Built with `-Dvenus=true -Dvrend=false -Drender-server-mode=thread`.
Meson needs a Python installation that has `mako`.

| Patch | Purpose |
|---|---|
| `0001` LINEAR dma-bufs on macOS | Emulates fd and dma-buf external memory and LINEAR-only DRM format modifiers on top of shared memory imported through `VK_EXT_external_memory_host`. See [design.md](design.md#vulkan-through-venus-and-kosmickrisp). |
| `0002` Mappable memory stays device local | Upstream moves the first memory type to index 1 behind a device-local-only type 0, and takes `DEVICE_LOCAL` off it. On a Mac that leaves no memory that is both device local and host visible, so Zink falls back to type 0 for memory it maps, and the map fails. Firefox crashed on start. |
| `0003` Preserve explicit row pitch | For KosmicKrisp, Venus forwards the producer’s single-plane linear dma-buf layout through image creation and memory queries. Other drivers retain the existing linear tiling translation. Pair with Mesa `0011`. |

## Mesa (KosmicKrisp)

The Mesa build selects only the KosmicKrisp Vulkan driver.

```
-Dvulkan-drivers=kosmickrisp -Dgallium-drivers= -Dopengl=false -Degl=disabled
-Dglx=disabled -Dgbm=disabled -Dplatforms= -Dllvm=enabled
```

### Correctness

| Patch | Purpose |
|---|---|
| `0001` Linear colour attachments | Allows colour attachments on linear images and rejects input attachments on them instead. |
| `0011` Padded linear images | Validates the row pitch from virglrenderer `0003` and uses it for the Metal texture, memory requirements and subresource layout. This prevents a 740-pixel Chromium window with 3,072-byte rows from being read as 2,960-byte rows. See the [row pitch tests](../tests/mesa/README.md). |
| `0013` Preserve push descriptors | Gives internal blits and resolves private descriptor storage so the next draw still samples the application’s texture. The [pixel tests](../tests/mesa/README.md#push-descriptors-across-internal-transfers) cover pending and uploaded descriptors. Adapted from [Steamac 0122](https://github.com/fxgl/steamac/blob/82976cf1ccc9bc8444e8c585bbbd5fc8dadd029c/host/kosmickrisp/patches/0122-kk-isolate-meta-push-descriptors.patch). |

### Draw performance

| Patch | Purpose |
|---|---|
| `0002` Unroll ahead of the render pass | The compute pass that unrolls a draw with primitive restart, which every WebGL 2 context enables, runs in a command buffer committed before the render pass. Previously the render pass was ended and reloaded around each such draw. |
| `0003` Parallel unrolls | Removes the barriers between those compute dispatches, so they no longer drain the GPU between draws. |

### Shader compilation

| Patch | Purpose | Measured effect |
|---|---|---|
| `0004` Compile as MSL 4.0 first | Tries MSL 4.0 before the version the OS offers | A page's largest shaders compile in 48 ms, down from 118 ms |
| `0007` Compile as MSL 2.4 first | Tries MSL 2.4 before newer versions. 394 of 400 logged shaders compile as 2.4. | A sampling fragment shader compiles in 12 ms, down from 42 ms |
| `0006` Compile on a thread pool | Compiles a pipeline's libraries and render state on four worker threads, and waits only where a draw first uses the pipeline | Loading a shader-heavy page cold: 2.5 to 2.7 s waiting at draws, down from 6.6 s on the context's thread |
| `0005` Log compiled shaders | With `MESA_KK_SHADER_LOG=DIR`, writes each compiled MSL source to a directory, so that `underlayd` can compile them again at start | — |
| `0009` Log render pipelines | Also logs each render pipeline with its state, so that a pipeline seen before costs a cache hit | 0.6 ms median, down from about 8 ms |
| `0010` Pipeline completion | Publish one compilation result to all waiting command buffers and stop recording on failure | [Concurrent draw regression test](../tests/mesa/README.md) |
| `0008` Compile counters | Exposes counts of pipelines compiled and draws that waited to the host process, for the app's frame statistics | — |
| `0012` Translated shader cache | Reuses precompiled NIR and translated MSL in memory and on disk. Invalid entries are rebuilt. Adapted from [Steamac 0054, 0055 and 0076](https://github.com/fxgl/steamac/tree/82976cf1ccc9bc8444e8c585bbbd5fc8dadd029c/host/kosmickrisp/patches). | [Reuse, corruption and concurrency tests](../tests/mesa/cache.md) |

The thread pool can be tuned with `MESA_KK_COMPILE_THREADS` and observed
with `MESA_KK_COMPILE_LOG=1`. `MESA_KK_MSL_FIRST` selects a different
first version.

## Linux kernel

`guest/kernel` is Arch Linux ARM's `linux-aarch64` recipe, packaged as
`linux-underlay`, with `underlay.config` merged over its configuration.

Linux 7.2 or later is required. `VIRTIO_GPU_F_BLOB_ALIGNMENT` makes the
guest align host-visible blobs to the 16 KiB pages that
Hypervisor.framework maps. Without it, `hv_vm_map` fails.

| Patch | Purpose | Enabled by |
|---|---|---|
| `0101` Host-paced page flips | Fences each flush of a blob primary plane and sends the page flip event when the host signals the fence, in place of the DRM vblank timer | `virtio_gpu.host_vblank=1` |
| `0102` Cursor plane for every compositor | Offers a 128×128 cursor plane for scaled desktops. The hotspot properties are available but optional, so compositors that do not set the capability still see the plane. | `virtio_gpu.cursor_hotspot=0` |
| `0103` Power supplies | Adds the `underlay_power` module: a mains supply `AC` and a battery `BAT0` whose state root writes through sysfs | Module load |
| `0104` Damage across page flips | Recomputes `ignore_damage_clips` on each plane check. Previously it stayed set after the first flip, so every flush covered the whole plane. | Always |
| `0105` Additional scanout formats | The primary plane accepts ARGB8888, XBGR8888 and ABGR8888 in addition to XRGB8888, which allows direct scanout of a full-screen client's buffer | Always |
| `0106` Blob sizes rounded up | A blob whose size is not a multiple of the host's alignment (the Mac's 16K pages) is rounded up instead of refused with `EINVAL`. Mesa aligns its requests since 26.2; a guest with an older Mesa, such as Debian 13, otherwise has no Vulkan. | Always |
| `0107` Host-paced flip timestamps | Stamps the flip event at the guest fence callback instead of using the previous guest timer tick. | `virtio_gpu.host_vblank=1` |

Patches `0001` to `0005` in the same directory come from Arch Linux ARM's
recipe and are not part of Underlay.

## Guest environment

The guest sets the following environment variables for every login.

| Variable | Value | Reason |
|---|---|---|
| `MESA_LOADER_DRIVER_OVERRIDE` | `zink` | Selects Zink for OpenGL |
| `MESA_GL_VERSION_OVERRIDE` | `4.6` | Zink reports GL 2.1 without transform feedback, which KosmicKrisp does not yet provide |
| `MESA_GLES_VERSION_OVERRIDE` | `3.2` | As above |
| `MESA_GLSL_VERSION_OVERRIDE` | `460` | As above |
| `VN_PERF` | `no_async_present` | Venus otherwise presents on a separate thread and drops presents after one failure, which left Qt Quick applications without a window if their first frame coincided with a resize |
