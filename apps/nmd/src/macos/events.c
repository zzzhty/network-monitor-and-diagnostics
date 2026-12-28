// Apple SDK boundary. Both sources run on one dedicated thread. No keys,
// addresses or interface names cross into the collector.
#include <SystemConfiguration/SystemConfiguration.h>
#include <IOKit/IOMessage.h>
#include <IOKit/pwr_mgt/IOPMLib.h>
#include <stdbool.h>

struct hints {
    io_connect_t power;
    bool changed;
    bool woke;
};

static void network_changed(SCDynamicStoreRef store, CFArrayRef keys, void *info) {
    (void)store;
    (void)keys;
    ((struct hints *)info)->changed = true;
}

static void power_changed(void *info, io_service_t service, natural_t kind, void *arg) {
    (void)service;
    struct hints *hints = info;
    switch (kind) {
    case kIOMessageCanSystemSleep:
    case kIOMessageSystemWillSleep:
        // Never wait for the collector or veto sleep.
        IOAllowPowerChange(hints->power, (long)arg);
        break;
    case kIOMessageSystemHasPoweredOn:
        hints->woke = true;
        break;
    }
}

static CFRunLoopSourceRef network_source(SCDynamicStoreRef store) {
    const void *patterns[] = {
        CFSTR("State:/Network/Global/(IPv4|IPv6|DNS|Proxies)"),
        CFSTR("State:/Network/Interface/[^/]+/Link"),
    };
    CFArrayRef watch = CFArrayCreate(NULL, patterns, sizeof(patterns) / sizeof(patterns[0]),
                                     &kCFTypeArrayCallBacks);
    if (!watch) return NULL;
    bool ok = SCDynamicStoreSetNotificationKeys(store, NULL, watch);
    CFRelease(watch);
    return ok ? SCDynamicStoreCreateRunLoopSource(NULL, store, 0) : NULL;
}

typedef bool (*publish_fn)(const void *, bool, bool, bool, bool);

static void release_power(io_connect_t connection, IONotificationPortRef port, io_object_t notifier) {
    if (notifier) IODeregisterForSystemPower(&notifier);
    if (port) IONotificationPortDestroy(port);
    if (connection) IOServiceClose(connection);
}

void nmd_observe_macos(const void *context, publish_fn publish) {
    struct hints hints = {0};
    CFRunLoopRef loop = CFRunLoopGetCurrent();
    CFStringRef mode = kCFRunLoopDefaultMode;
    SCDynamicStoreContext sc = {0, &hints, NULL, NULL, NULL};
    SCDynamicStoreRef store = SCDynamicStoreCreate(NULL, CFSTR("nmd"), network_changed, &sc);
    CFRunLoopSourceRef network = store ? network_source(store) : NULL;
    if (network) CFRunLoopAddSource(loop, network, mode);

    IONotificationPortRef port = NULL;
    io_object_t notifier = IO_OBJECT_NULL;
    hints.power = IORegisterForSystemPower(&hints, &port, power_changed, &notifier);
    CFRunLoopSourceRef power = hints.power && port ? IONotificationPortGetRunLoopSource(port) : NULL;
    if (power) {
        CFRunLoopAddSource(loop, power, mode);
    } else {
        // Never leave a registration that cannot acknowledge sleep.
        release_power(hints.power, port, notifier);
    }

    while (publish(context, network != NULL, power != NULL, hints.changed, hints.woke)
           && (network || power)) {
        hints.changed = hints.woke = false;
        SInt32 result = CFRunLoopRunInMode(mode, 0.25, true);
        if (result == kCFRunLoopRunFinished || result == kCFRunLoopRunStopped) {
            publish(context, false, false, false, false);
            break;
        }
    }

    if (power) {
        CFRunLoopRemoveSource(loop, power, mode);
        release_power(hints.power, port, notifier);
    }
    if (network) {
        CFRunLoopRemoveSource(loop, network, mode);
        CFRelease(network);
    }
    if (store) CFRelease(store);
}

// Called on the collector thread, outside the sleep acknowledgement path.
int nmd_has_primary(bool ipv6) {
    CFStringRef key = ipv6 ? CFSTR("State:/Network/Global/IPv6") : CFSTR("State:/Network/Global/IPv4");
    CFPropertyListRef value = SCDynamicStoreCopyValue(NULL, key);
    if (!value) return SCError() == kSCStatusNoKey ? 0 : -1;
    int result = -1;
    if (CFGetTypeID(value) == CFDictionaryGetTypeID()) {
        CFStringRef name = CFDictionaryGetValue(value, kSCDynamicStorePropNetPrimaryInterface);
        if (!name) result = 0;
        else if (CFGetTypeID(name) == CFStringGetTypeID()) result = CFStringGetLength(name) > 0;
    }
    CFRelease(value);
    return result;
}
