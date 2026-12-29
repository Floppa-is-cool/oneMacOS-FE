# OneMacOS-FE

**Experimental native ARM64 iKernel port for SM-X520 Wi-Fi. No hardware boot has been verified.** Start with [the device instructions and rollback procedure](HARDWARE.md). See [build instructions](BUILD.md) and [host results](REPORT.md).

This fork keeps OneiOS's iKernel, Reims and Metal2Vulkan route. The FE controller is a separate APK with no network permission or switch action. It uses the original OneOS model module with [one local patch](0001-sm-x520-preflight.patch). The general OneOS verdict still refuses s5e8855. The FE-only verdict requires the exact model and device, Exynos 1580 and the Android Vulkan floor, and returns Unknown until live checks. No global allowlist was widened.

The runtime adds one strict, untested host profile. It refuses a mismatched forced profile. Its configuration selects the stock loader, DRM and trackpad input. The mode picker accepts only an advertised Exynos DSI mode at 2304 by 1440 or its transpose, rounded to 90 Hz. Existing macOS geometry sends a 2304 by 1440 desktop and applies matching scanout and touch turns. Density is an estimate of 249 ppi from a 10.9-inch diagonal.

The FE switch runs the upstream hardware Metal preflight, checks the selected Xclipse identity and invokes a one-shot Android Vulkan program. That program draws four color clears into an off-screen Android hardware buffer, checks sync and reads samples before importing the DMA-BUF into the Exynos display driver. It never requests DRM master or commits a frame. Only an explicit manual session after the stage checks may enter the upstream switch. The switch repeats the same hardware checks each time. The watchdog, thermal limits, key readers, return script and macOS bridges are upstream code.

Sources and notices remain under their original terms. See the parent LICENSE and CREDITS.md, app/LICENSE and app/NOTICE, iDroid's license, runtime LICENSE.ikernel and the GPU license notices. No Apple firmware belongs in source control or distributed artifacts.
