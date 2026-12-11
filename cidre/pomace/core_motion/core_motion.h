//
//  core_motion.h
//  core_motion
//
//  Created by Yury Korolev on 1/19/24.
//

#import <CoreMotion/CoreMotion.h>

NS_ASSUME_NONNULL_BEGIN

Class CM_HEADPHONE_MOTION_MANAGER;

__attribute__((constructor))
static void core_motion_initializer(void)
{
    static int initialized = 0;
    if (!initialized) {
        initialized = 1;

        CM_HEADPHONE_MOTION_MANAGER = NSClassFromString(@"CMHeadphoneMotionManager");

    }
}

NS_ASSUME_NONNULL_END
