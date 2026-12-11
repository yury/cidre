//
//  cl.h
//  cl
//
//  Created by Yury Korolev on 1/21/24.
//

#import <CoreLocation/CoreLocation.h>

NS_ASSUME_NONNULL_BEGIN

Class CL_BEACON_IDENTITY_CONDITION;
Class CL_CONDITION;
Class CL_LOCATION_UPDATER;
Class CL_UPDATE;

__attribute__((constructor))
static void cl_initializer(void)
{
    static int initialized = 0;
    if (!initialized) {
        initialized = 1;
        
        CL_BEACON_IDENTITY_CONDITION = NSClassFromString(@"CLBeaconIdentityCondition");
        CL_CONDITION = NSClassFromString(@"CLCondition");
        CL_LOCATION_UPDATER = NSClassFromString(@"CLLocationUpdater");
        CL_UPDATE = NSClassFromString(@"CLUpdate");
    }
}

NS_ASSUME_NONNULL_END
