// Nimbra's Dock tile plug-in: keeps the app icon picked in Settings › Appearance › App Icon
// on the Dock while Nimbra is closed (while it runs, the app sets its own, src/app_icon.rs).
//
// macOS loads it into the Dock (Info.plist: NSDockTilePlugIn) for a Nimbra kept in the
// Dock. It reads the choice the app keeps in its preferences (`DockIcon`, a key such as
// "full-moon"), shows that icon from the app's Resources/AppIcons, and shows it again when
// the app says the choice changed. The default ("nimbra", or nothing) is the bundle's own.

#import <AppKit/AppKit.h>

static NSString *const AppDomain = @"com.riangle.nimbra";
static NSString *const ChoiceKey = @"DockIcon";
static NSString *const ChangedNotification = @"com.riangle.nimbra.DockIconChanged";

@interface NimbraDockTile : NSObject <NSDockTilePlugIn>
@property(nonatomic, strong) NSDockTile *tile;
@property(nonatomic, strong) id observer;
@end

@implementation NimbraDockTile

- (void)setDockTile:(NSDockTile *)dockTile {
    if (self.observer) {
        [[NSDistributedNotificationCenter defaultCenter] removeObserver:self.observer];
        self.observer = nil;
    }
    self.tile = dockTile;
    if (!dockTile) {
        return;
    }
    __weak NimbraDockTile *weakSelf = self;
    self.observer = [[NSDistributedNotificationCenter defaultCenter]
        addObserverForName:ChangedNotification
                    object:nil
                     queue:[NSOperationQueue mainQueue]
                usingBlock:^(NSNotification *note) {
                  [weakSelf show];
                }];
    [self show];
}

/// The key the app kept, if it is one of ours: lowercase letters and hyphens only, so it
/// can never name a file outside AppIcons.
- (NSString *)choice {
    CFPreferencesAppSynchronize((__bridge CFStringRef)AppDomain);
    id value = CFBridgingRelease(
        CFPreferencesCopyAppValue((__bridge CFStringRef)ChoiceKey, (__bridge CFStringRef)AppDomain));
    if (![value isKindOfClass:[NSString class]]) {
        return nil;
    }
    NSString *key = value;
    NSCharacterSet *allowed =
        [NSCharacterSet characterSetWithCharactersInString:@"abcdefghijklmnopqrstuvwxyz-"];
    if (key.length == 0 || key.length > 40 ||
        [key rangeOfCharacterFromSet:[allowed invertedSet]].location != NSNotFound ||
        [key isEqualToString:@"nimbra"]) {
        return nil;
    }
    return key;
}

- (void)show {
    NSDockTile *tile = self.tile;
    if (!tile) {
        return;
    }
    NSImage *image = nil;
    NSString *key = [self choice];
    if (key) {
        // Contents/PlugIns/NimbraDockTile.docktileplugin, up to Contents.
        NSURL *contents = [[[NSBundle bundleForClass:[self class]] bundleURL]
                              URLByDeletingLastPathComponent].URLByDeletingLastPathComponent;
        NSURL *url = [[contents URLByAppendingPathComponent:@"Resources/AppIcons"]
            URLByAppendingPathComponent:[key stringByAppendingPathExtension:@"png"]];
        image = [[NSImage alloc] initWithContentsOfURL:url];
    }
    if (image) {
        NSImageView *view = [NSImageView imageViewWithImage:image];
        view.imageScaling = NSImageScaleProportionallyUpOrDown;
        tile.contentView = view;
    } else {
        tile.contentView = nil;
    }
    [tile display];
}

@end
