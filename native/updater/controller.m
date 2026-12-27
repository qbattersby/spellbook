#import <AppKit/AppKit.h>
#import <Sparkle/Sparkle.h>
#include <stdbool.h>

typedef enum { Idle, Checking, Current, Available, Failed, Unavailable } UpdateState;

@interface SpellbookUpdates : NSObject <SPUUpdaterDelegate>
@property(nonatomic, strong) SPUStandardUpdaterController *controller;
@property(nonatomic) UpdateState state;
@property(nonatomic) BOOL editing;
@property(nonatomic, copy) void (^resumeInstall)(void);
@end

@implementation SpellbookUpdates
- (void)updater:(SPUUpdater *)updater didFindValidUpdate:(SUAppcastItem *)item {
    self.state = Available;
}

- (void)updaterDidNotFindUpdate:(SPUUpdater *)updater error:(NSError *)error {
    NSInteger reason = [error.userInfo[SPUNoUpdateFoundReasonKey] integerValue];
    self.state = (reason == SPUNoUpdateFoundReasonOnLatestVersion ||
                  reason == SPUNoUpdateFoundReasonOnNewerThanLatestVersion) ? Current : Idle;
}

- (void)updater:(SPUUpdater *)updater didFinishUpdateCycleForUpdateCheck:(SPUUpdateCheck)check
          error:(NSError *)error {
    if (error && !([error.domain isEqualToString:SUSparkleErrorDomain] && error.code == SUNoUpdateError)) {
        self.state = error.code == SUInstallationCanceledError ? Idle : Failed;
    } else if (self.state == Checking) {
        self.state = Idle;
    }
}

// An automatic check can finish after the user starts editing a card.
// Hold the installation until the editor has saved or discarded its draft.
- (BOOL)updater:(SPUUpdater *)updater shouldPostponeRelaunchForUpdate:(SUAppcastItem *)item
          untilInvokingBlock:(void (^)(void))installHandler {
    if (!self.editing) return NO;
    self.resumeInstall = installHandler;
    return YES;
}
@end

static SpellbookUpdates *updates;

void SBStartUpdates(void) {
    if (!NSThread.isMainThread || updates || ![NSBundle.mainBundle objectForInfoDictionaryKey:@"SUFeedURL"]) return;
    updates = [SpellbookUpdates new];
    updates.controller = [[SPUStandardUpdaterController alloc] initWithStartingUpdater:NO
        updaterDelegate:updates userDriverDelegate:nil];
    NSError *error = nil;
    if (![updates.controller.updater startUpdater:&error]) {
        NSLog(@"Cannot start Spellbook updates: %@", error.localizedDescription);
        updates.state = Unavailable;
    }
}

void SBCheckUpdates(void) {
    if (!NSThread.isMainThread || updates.editing || !updates.controller.updater.canCheckForUpdates) return;
    updates.state = Checking;
    [updates.controller checkForUpdates:nil];
}

int SBUpdateState(void) {
    if (!NSThread.isMainThread || !updates) return Unavailable;
    return updates.state;
}

bool SBCheckDaily(void) {
    return NSThread.isMainThread && updates.controller.updater.automaticallyChecksForUpdates;
}

void SBSetCheckDaily(bool enabled) {
    if (NSThread.isMainThread) updates.controller.updater.automaticallyChecksForUpdates = enabled;
}

void SBSetEditing(bool editing) {
    if (!NSThread.isMainThread || !updates) return;
    updates.editing = editing;
    if (!editing && updates.resumeInstall) {
        void (^resume)(void) = updates.resumeInstall;
        updates.resumeInstall = nil;
        dispatch_async(dispatch_get_main_queue(), resume);
    }
}
