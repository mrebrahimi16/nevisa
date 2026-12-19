#include "native.h"
#import <Cocoa/Cocoa.h>
#import <AudioToolbox/AudioToolbox.h>
#import <AVFoundation/AVFoundation.h>
#import <ApplicationServices/ApplicationServices.h>

typedef struct { void *ctx; Sink sink; bool done; OSStatus error; } Input;
static void received(void *data, AudioQueueRef queue, AudioQueueBufferRef buffer,
                     const AudioTimeStamp *time, UInt32 packets,
                     const AudioStreamPacketDescription *descriptions) {
    Input *input=data;
    if (input->done) return;
    if (!input->sink(input->ctx,buffer->mAudioData,buffer->mAudioDataByteSize/2)) {
        input->done=true;
        return;
    }
    input->error=AudioQueueEnqueueBuffer(queue,buffer,0,NULL);
}

int capture(void *ctx, Sink sink) {
    @autoreleasepool {
        if ([AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio] == AVAuthorizationStatusNotDetermined) {
            dispatch_semaphore_t ready=dispatch_semaphore_create(0);
            [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio completionHandler:^(BOOL granted){
                dispatch_semaphore_signal(ready);
            }];
            dispatch_semaphore_wait(ready,DISPATCH_TIME_FOREVER);
        }
        if ([AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio] != AVAuthorizationStatusAuthorized) return -1;
        AudioStreamBasicDescription fmt={16000,kAudioFormatLinearPCM,
            kLinearPCMFormatFlagIsSignedInteger|kLinearPCMFormatFlagIsPacked,2,1,2,1,16,0};
        Input input={ctx,sink,false,0};
        AudioQueueRef queue=NULL;
        // Deliver audio on this thread so Rust owns the callback context until disposal.
        OSStatus code=AudioQueueNewInput(&fmt,received,&input,CFRunLoopGetCurrent(),
            kCFRunLoopDefaultMode,0,&queue);
        if (code) return code;
        for (int i=0;i<3 && !code;i++) {
            AudioQueueBufferRef buffer;
            code=AudioQueueAllocateBuffer(queue,3200,&buffer);
            if (!code) code=AudioQueueEnqueueBuffer(queue,buffer,0,NULL);
        }
        if (!code) code=AudioQueueStart(queue,NULL);
        while (!code && !input.error && !input.done) {
            CFRunLoopRunInMode(kCFRunLoopDefaultMode,0.15,true);
            if (!sink(ctx,NULL,0)) input.done=true;
        }
        AudioQueueDispose(queue,true);
        return code ? code : input.error;
    }
}

static NSPanel *panel;
static NSButton *record, *copyButton;
static NSPopUpButton *language, *pauseBox;
static NSTextField *statusLabel;
static BOOL active;
static AXUIElementRef target;

static AXUIElementRef focused(void) {
    if (!AXIsProcessTrusted()) return NULL;
    AXUIElementRef system=AXUIElementCreateSystemWide();
    CFTypeRef field=NULL;
    AXUIElementCopyAttributeValue(system,kAXFocusedUIElementAttribute,&field);
    CFRelease(system);
    return (AXUIElementRef)field;
}
bool insert_phrase(const char *text) {
    if (!target) return false;
    AXUIElementRef current=focused();
    if (!current) return false;
    bool same=CFEqual(current,target);
    CFRelease(current);
    if (!same) return false;
    CFTypeRef role=NULL;
    AXUIElementCopyAttributeValue(target,kAXSubroleAttribute,&role);
    if (role) {
        bool secure=CFEqual(role,kAXSecureTextFieldSubrole);
        CFRelease(role);
        if (secure) return false;
    }
    CFTypeRef range=NULL;
    CFRange selection;
    if (AXUIElementCopyAttributeValue(target,kAXSelectedTextRangeAttribute,&range)!=kAXErrorSuccess) return false;
    bool empty=CFGetTypeID(range)==AXValueGetTypeID() &&
        AXValueGetValue((AXValueRef)range,kAXValueCFRangeType,&selection) && selection.length==0;
    CFRelease(range);
    return empty && AXUIElementSetAttributeValue(target,kAXSelectedTextAttribute,
        (__bridge CFStringRef)[NSString stringWithUTF8String:text])==kAXErrorSuccess;
}
void copy_text(const char *text) {
    NSPasteboard *board=NSPasteboard.generalPasteboard;
    [board clearContents];
    [board setString:[NSString stringWithUTF8String:text] forType:NSPasteboardTypeString];
}

void display(const char *status, bool running, bool stopping, bool copy) {
    active=running;
    statusLabel.stringValue=[NSString stringWithUTF8String:status];
    record.title=running ? @"Stop recording" : @"Start recording";
    record.enabled=!stopping;
    language.enabled=pauseBox.enabled=!running;
    copyButton.enabled=copy;
    if (!running && target) { CFRelease(target); target=NULL; }
}

@interface Controls : NSObject <NSWindowDelegate>
@end
@implementation Controls
- (void)toggle:(id)sender {
    if (!active) target=focused();
    if (toggle_record(language.indexOfSelectedItem,pauseBox.indexOfSelectedItem)) {
        [NSTimer scheduledTimerWithTimeInterval:0.075 repeats:YES block:^(NSTimer *timer) {
            if (!poll_events()) [timer invalidate];
        }];
    }
}
- (void)copyLast:(id)sender { copy_last(); }
- (BOOL)windowShouldClose:(NSWindow *)window {
    if (active) { if (record.enabled) [self toggle:nil]; return NO; }
    [NSApp terminate:nil];
    return YES;
}
@end

static NSPopUpButton *choices(NSString *title,NSArray *items,int index,int y) {
    NSTextField *label=[NSTextField labelWithString:title];
    label.frame=NSMakeRect(18,y,100,24);
    [panel.contentView addSubview:label];
    NSPopUpButton *menu=[[NSPopUpButton alloc] initWithFrame:NSMakeRect(130,y,190,28) pullsDown:NO];
    [menu addItemsWithTitles:items];
    [menu selectItemAtIndex:index];
    [panel.contentView addSubview:menu];
    return menu;
}

int desktop(bool start) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        Controls * __attribute__((objc_precise_lifetime)) controls=[Controls new];
        panel=[[NSPanel alloc] initWithContentRect:NSMakeRect(0,0,338,242)
            styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable|NSWindowStyleMaskNonactivatingPanel
            backing:NSBackingStoreBuffered defer:NO];
        panel.title=@"Nevisa ? Offline dictation";
        panel.delegate=controls;
        panel.floatingPanel=YES;
        panel.hidesOnDeactivate=NO;
        panel.level=NSFloatingWindowLevel;
        record=[NSButton buttonWithTitle:@"Start recording" target:controls action:@selector(toggle:)];
        record.frame=NSMakeRect(14,185,310,40);
        [panel.contentView addSubview:record];
        language=choices(@"Language",@[@"Auto",@"English",@"Persian"],0,144);
        pauseBox=choices(@"Pause",@[@"0.5 s",@"1 s",@"2 s",@"3 s"],1,105);
        copyButton=[NSButton buttonWithTitle:@"Copy" target:controls action:@selector(copyLast:)];
        copyButton.frame=NSMakeRect(14,62,310,32);
        [panel.contentView addSubview:copyButton];
        statusLabel=[NSTextField wrappingLabelWithString:@"Ready"];
        statusLabel.frame=NSMakeRect(18,6,302,46);
        [panel.contentView addSubview:statusLabel];
        display("Ready",false,false,false);
        [panel center];
        [panel orderFrontRegardless];
        if (start) [controls toggle:nil];
        [NSApp run];
        return 0;
    }
}
