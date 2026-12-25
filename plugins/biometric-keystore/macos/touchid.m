#import <Foundation/Foundation.h>
#import <LocalAuthentication/LocalAuthentication.h>

int macos_touchid_available(void) {
    @autoreleasepool {
        LAContext *context = [[LAContext alloc] init];
        NSError *error = nil;
        BOOL canEval = [context canEvaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics error:&error];
        return canEval ? 1 : 0;
    }
}

int macos_touchid_authenticate(const char *reason_cstr) {
    @autoreleasepool {
        LAContext *context = [[LAContext alloc] init];
        NSError *error = nil;
        if (![context canEvaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics error:&error]) {
            return 0;
        }
        NSString *reason = reason_cstr ? [NSString stringWithUTF8String:reason_cstr] : @"Authenticate with Touch ID";
        dispatch_semaphore_t sema = dispatch_semaphore_create(0);
        __block int result = 0;
        [context evaluatePolicy:LAPolicyDeviceOwnerAuthenticationWithBiometrics
                localizedReason:reason
                          reply:^(BOOL success, NSError *evalError) {
            result = success ? 1 : 0;
            dispatch_semaphore_signal(sema);
        }];
        dispatch_semaphore_wait(sema, DISPATCH_TIME_FOREVER);
        return result;
    }
}
