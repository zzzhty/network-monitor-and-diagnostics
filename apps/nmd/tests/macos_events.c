// Exercise the SDK callbacks with synthetic messages and store replies.
// Never register with the power manager or read the host's network state.
#include <assert.h>
#include <SystemConfiguration/SystemConfiguration.h>
#include <IOKit/IOMessage.h>
#include <IOKit/pwr_mgt/IOPMLib.h>

static int acknowledgements;
static void allow(io_connect_t connection, long tag) {
    assert(connection == 42 && tag == 71);
    acknowledgements++;
}

static CFPropertyListRef reply;
static CFStringRef expected_key;
static CFPropertyListRef fixture_copy(SCDynamicStoreRef store, CFStringRef key) {
    (void)store;
    assert(CFEqual(key, expected_key));
    return CFRetain(reply);
}

#define IOAllowPowerChange allow
#define SCDynamicStoreCopyValue fixture_copy
#include "../src/macos/events.c"

int main(void) {
    struct hints hints = {.power = 42};
    power_changed(&hints, 0, kIOMessageCanSystemSleep, (void *)71);
    assert(acknowledgements == 1);
    power_changed(&hints, 0, kIOMessageSystemWillSleep, (void *)71);
    assert(acknowledgements == 2);
    power_changed(&hints, 0, kIOMessageSystemWillNotSleep, NULL);
    power_changed(&hints, 0, kIOMessageSystemWillPowerOn, NULL);
    assert(!hints.woke);
    power_changed(&hints, 0, kIOMessageSystemHasPoweredOn, NULL);
    assert(hints.woke && !hints.changed && acknowledgements == 2);
    network_changed(NULL, NULL, &hints);
    assert(hints.woke && hints.changed);

    expected_key = CFSTR("State:/Network/Global/IPv4");
    reply = CFSTR("bad");
    assert(nmd_has_primary(false) == -1);
    CFMutableDictionaryRef d = CFDictionaryCreateMutable(NULL, 0, &kCFTypeDictionaryKeyCallBacks,
                                                          &kCFTypeDictionaryValueCallBacks);
    reply = d;
    expected_key = CFSTR("State:/Network/Global/IPv6");
    assert(nmd_has_primary(true) == 0);
    CFDictionarySetValue(d, kSCDynamicStorePropNetPrimaryInterface, CFSTR("fixture"));
    assert(nmd_has_primary(true) == 1);
    CFDictionarySetValue(d, kSCDynamicStorePropNetPrimaryInterface, kCFBooleanFalse);
    assert(nmd_has_primary(true) == -1);
    CFRelease(d);
}
