//
//  ut.h
//  ut
//
//  Created by Yury Korolev on 12/11/23.
//

#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

NS_ASSUME_NONNULL_BEGIN

__attribute__((constructor))
static void ut_initializer(void)
{
    static int initialized = 0;
    if (!initialized) {
        initialized = 1;

    }
}

NS_ASSUME_NONNULL_END

