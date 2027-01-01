# Vencord plugins on Phoenix

Compared on 2027-01-01: Vencord at `39263b01` (175 plugins with its internal ones), this repository at `71b30a98` (99 listed plugins) and [sunbird-tools/plugins](https://github.com/sunbird-tools/plugins) at `de26ecf` (13, in Sunbird's registry).

No Vencord plugin runs on Phoenix as it is. They are TypeScript for Discord's web client, 136 of the 175 patch its webpack modules, and Phoenix has no webpack, React, DOM or Chromium page to patch. What ports is the behavior and the settings, written again in Rust against `sunbird-sdk`.

| Class | Plugins |
|---|---|
| Already there | 77 |
| Missing, possible with today's plugin API | 27 |
| Missing, needs a new host hook first | 46 |
| No meaning on Phoenix | 20 |
| Left out on purpose | 5 |

The classes come from reading each plugin's description and the interfaces in `wit/`. "Already there" means a plugin for the same job exists, not that every setting matches, and nothing below was tried on a signed-in client. A port is done when a scenario in `crates/plugin-harness/tests/plugins/` holds it to the behavior it copies.

Vencord is GPL-3.0-or-later and this repository is EUPL-1.2. Write ports from the behavior. Code copied from Vencord would put the combined work under the GPL, and needs its notice kept.

## Missing, possible with today's plugin API

| Vencord plugin | What it would use |
|---|---|
| AddAttachments | `add-edit-button`, `file-picker`, `discord-write` |
| CopyEmojiMarkdown | message menu row and `copy` |
| CopyFileContents | message action, `http`, `copy` |
| CustomRPC | rewrite the presence frame with `gateway-send` |
| DirectFileDownload | message action and `save-to-downloads` |
| ExpressionManager | message menu row, server picker dialog, `discord-write` |
| ForceOwnerCrown | name decoration, owner from the cache |
| FriendInvites | commands and `discord-write` |
| GreetStickerPicker | message action and `discord-write` |
| IgnoreActivities | filter the presence frame with `gateway-send` |
| iLoveSpam | clear the spammer flag with `rewrite` |
| KeepCurrentChannel | `current-place`, settings, `open-url` with a `discord://` link |
| MessageClickActions | `add-message-click`, `keys-held`, `start-gesture`; taptap has the double click |
| MessageLinkEmbeds | add an embed with `rewrite`, message from the cache or `discord-read` |
| MusicRichPresence | CustomRPC's presence frame, track over `http` |
| MutualGroupDMs | `add-profile-section`, groups from the cache |
| OverrideForumDefaults | set the channel's defaults with `rewrite` |
| PauseInvitesForever | server menu row and `discord-write` |
| petpet | command, GIF encoded in the plugin, upload |
| QuickReply | `add-shortcut` and `start-gesture` |
| SecretRingToneEnabler | `sounds` |
| ShowConnections | `add-profile-section`, profile over `discord-read` |
| SpotifyControls | `add-user-panel`, Spotify's API with Discord's connection |
| SpotifyShareCommands | command and the Spotify activity |
| UserMessagesPronouns | name decoration, profile over `discord-read` |
| VencordToolbox | `add-status-action`-style button and a dialog |
| VoiceDownload | message action and `save-to-downloads` |

## Missing, needs a new host hook first

A hook belongs in `crates/runtime-desktop` and its locator in `crates/sigs`, which goes upstream first ([fork.md](fork.md)).

| Vencord plugin | What the host lacks |
|---|---|
| AccountPanelServerProfile | right click on the account panel, and opening a profile in a server |
| AlwaysAnimate | the flag Phoenix's image elements animate on |
| AlwaysTrust | the untrusted link and file dialogs |
| BetterGifAltText | the GIF element's label |
| BetterGifPicker | the picker's first tab |
| BetterRoleContext | a role menu target |
| BetterRoleDot | the role dot's click and the name's color together |
| BetterSearch | the search box's filters |
| BetterSessions | the Devices settings page |
| BetterSettings | the settings modal's opening |
| BetterUploadButton | the upload button's clicks |
| ColorSighted | the status icon's shape |
| Decor | an avatar decoration from a host outside Discord's CDN |
| DontRoundMyTimestamps | the relative time formatter |
| FavoriteEmojiFirst | the emoji autocomplete's order |
| FixImagesQuality | the size in media URLs |
| FixSpotifyEmbeds | the Spotify embed's page, as better-youtube-embeds has for YouTube |
| FullSearchContext | the menu on search results |
| ImageFilename | a tooltip on attachments |
| ImplicitRelationships | a section in the Friends list |
| IrcColors | the author name's color per user |
| LoadingQuotes | the loading screen's text |
| MutedServersActivityBadge | the server badge's muted check |
| NoMaskedUrlPaste | the composer's paste |
| NoMiddleClickPaste | the composer's primary-selection paste on Linux |
| NoMosaic | the attachment grid's layout |
| NoOnboardingDelay | the onboarding timer |
| NoServerEmojis | the emoji autocomplete's sources |
| NoSystemBadge | the taskbar badge's count |
| oneko | an overlay that follows the pointer |
| OpenInApp | links as they open |
| PictureInPicture | a second always-on-top video surface |
| ReplaceGoogleSearch | the menu on selected text |
| ReplyTimestamp | a decoration in the reply preview |
| RevealAllSpoilers | the spoiler element's state |
| ShikiCodeblocks | the code block's highlighter |
| SortFriendRequests | the pending list's order |
| StickerPaste | a sticker attached to the draft |
| StreamerModeOnStream | a write to the client's streamer mode setting |
| TypingTweaks | the typing line's contents |
| UnlockedAvatarZoom | the crop slider's maximum |
| USRBG | a banner from a host outside Discord's CDN |
| ValidReply | a fetch for the reply preview |
| VcNarrator | text to speech |
| VolumeBooster | the volume slider's maximum and the mixer's gain |
| XSOverlay | a local socket for plugins |

## Left out on purpose

This fork does not get around access restrictions or paid features.

| Vencord plugin | Why |
|---|---|
| Experiments | opens features Discord limits to staff and test groups |
| FakeNitro | stands in for paid features. Sunbird's registry has one, and this fork's host refuses the unlocks it asks for |
| PermissionFreeWill | removes the client's guard on permission edits |
| ShowHiddenChannels | lists channels a server hides from the user |
| ShowHiddenThings | shows moderator-only views without the permission |

## No meaning on Phoenix

| Vencord plugin | Why |
|---|---|
| BlockPhoenix | stops Discord's move to Phoenix |
| ConcatenatedComponentExtractor | webpack |
| ConsoleJanitor | browser console |
| ConsoleShortcuts | browser console |
| DevCompanion | Vencord's own tooling |
| DisableDeepLinks | web client only |
| F8Break | Chromium's debugger |
| FixCodeblockGap | web layout bug |
| FixDiscordCss | CSS |
| NoDevtoolsWarning | browser console |
| ReactErrorDecoder | React |
| StartupTimings | web bundle timings |
| SupportHelper | Vencord's support channel |
| VesktopPatches | Vesktop |
| WebContextMenus | web client only |
| WebKeybinds | web client only |
| WebPWA | web client only |
| WebRichPresence (arRPC) | web client only |
| WebScreenShare | web client only |
| WebScreenShareFixes | web client only |

## Already there

"registry" marks plugins from sunbird-tools/plugins, which are not built here.

| Vencord plugin | Counterpart |
|---|---|
| AlwaysExpandRoles | always-expand-roles |
| AnonymiseFileNames | anonymise-file-names |
| AutoDNDWhilePlaying | auto-dnd-while-playing |
| BetterFolders | better-folders |
| BetterYouTubeEmbeds | better-youtube-embeds, for the ads only |
| BiggerStreamPreview | bigger-stream-preview |
| BlurNSFW | blur-nsfw |
| CallTimer | call-timer |
| CharacterCounter | character-counter |
| ClearURLs | clear-urls |
| ClientTheme | built in: Themes, Custom Color |
| CopyUserURLs | copy-user-urls |
| CrashHandler | built in: safe mode and recovery |
| CustomCommands | message-tags |
| CustomIdle | custom-idle |
| Dearrow | dearrow |
| DisableCallIdle | disable-call-idle |
| EditUsers | edit-users |
| FakeProfileThemes | fake-profile-themes |
| GameActivityToggle | game-activity-toggle |
| GifPaste | gif-paste |
| GifProviderSwitcher | gif-provider-switcher (registry) |
| HideMedia | hide-media |
| ImageLink | show-image-links |
| ImageZoom | image-zoom |
| JumpToTop | jump-to-top |
| MemberCount | member-count |
| MentionAvatars | mention-avatars (registry) |
| MessageLatency | message-latency |
| MessageLogger | message-logger (registry) |
| MoreQuickReactions | more-quick-reactions |
| NewGuildSettings | new-guild-settings |
| NoBlockedMessages | no-blocked-messages |
| NoF1 | no-f1 |
| NoPendingCount | no-pending-count |
| NoProfileThemes | no-profile-themes |
| NoReplyMention | no-reply-mention |
| NotificationVolume | notification-volume |
| NoTrack | no-telemetry |
| NoTypingAnimation | no-animations |
| NoUnblockToJump | no-unblock-to-jump |
| OnePingPerDM | one-ping-per-dm |
| PermissionsViewer | permissions-viewer (registry) |
| PinDMs | pin-dms |
| PlainFolderIcon | better-folders |
| PlatformIndicators | platform-indicators (registry) |
| PreviewMessage | preview-message |
| QuickMention | quick-mention |
| ReadAllNotificationsButton | read-all |
| RelationshipNotifier | relationship-notifier (registry) |
| ReverseImageSearch | reverse-image-search |
| ReviewDB | reviewdb (registry) |
| RoleColorEverywhere | role-color-everywhere (registry) |
| SendTimestamps | send-timestamps |
| ServerInfo | server-details (registry) |
| ServerListIndicators | server-list-indicators |
| Settings | built in: Sunbird's settings pages |
| ShowAllMessageButtons | show-all-message-buttons (registry) |
| ShowMeYourName | show-me-your-name |
| ShowTimeoutDuration | show-timeout-duration |
| SilentMessageToggle | silent-message-toggle |
| SilentTyping | silent-typing |
| SpotifyCrack | spotify-tweaks, without Listen Along on a free account |
| SuperReactionTweaks | always-super, without the limit on how many play at once |
| TextReplace | text-replace |
| ThemeAttributes | built in: element rules (docs/element-rules.md) |
| Translate | translate |
| TypingIndicator | typing-indicator |
| Unindent | unindent |
| UnsuppressEmbeds | unsuppress-embeds |
| UserVoiceShow | voice-indicator |
| ValidUser | valid-user |
| ViewIcons | view-icons |
| ViewRaw | view-raw |
| VoiceChatDoubleClick | double-click-voice-channel |
| VoiceMessages | voice-message-button |
| WhoReacted | who-reacted |

## Only in Sunbird

These have no Vencord counterpart: active-account-badge, audio-spectrum, block-keywords, clip-upload, collapse-channels, ctrl-enter-send, cursor-screenshare, custom-sounds, custom-timestamps, desktop-themes, emoji-spam, favorite-anything, fix-embeds, font-changer, gif-links, gif-names, gif-shuffle, global-badges, hide-composer-buttons, horizontal-server-list, ignore-calls, magnet-links, middle-click-autoscroll, native-titlebar, no-accidental-calls, no-ads, no-haptics, questify, quick-delete, scroll-speed-fix, send-and-forget, server-time-limit, session-notifier, shortcut-screenshare, spoiler-mode, stream-codec-selector, and from the registry keyword-notify, shader-background. taptap covers part of MessageClickActions.
