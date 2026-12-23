# Telegram WebApp API Coverage

<!--
[webapp_api_status]
latest_version = "10.1"
covered_version = "10.1"
coverage_commit = "fe0b40a"
coverage_date = "2026-12-23"
source_url = "https://core.telegram.org/bots/webapps"
latest_version_probe_url = "https://core.telegram.org/bots/webapps.md"
-->

This checklist tracks support for the [Telegram Web Apps JavaScript API](https://core.telegram.org/bots/webapps). Mark items as they are implemented.

## Methods

- [x] ready ([bcce132](https://github.com/RAprogramm/telegram-webapp-sdk/commit/bcce132))
- [x] expand ([bcce132](https://github.com/RAprogramm/telegram-webapp-sdk/commit/bcce132))
- [x] close ([bcce132](https://github.com/RAprogramm/telegram-webapp-sdk/commit/bcce132))
- [x] sendData ([bcce132](https://github.com/RAprogramm/telegram-webapp-sdk/commit/bcce132))
- [x] openLink ([840ace1](https://github.com/RAprogramm/telegram-webapp-sdk/commit/840ace1))
- [x] openTelegramLink ([840ace1](https://github.com/RAprogramm/telegram-webapp-sdk/commit/840ace1))
- [x] openInvoice ([840ace1](https://github.com/RAprogramm/telegram-webapp-sdk/commit/840ace1))
- [x] switchInlineQuery ([a098e00](https://github.com/RAprogramm/telegram-webapp-sdk/commit/a098e00))
- [x] showAlert ([bcce132](https://github.com/RAprogramm/telegram-webapp-sdk/commit/bcce132))
- [x] showConfirm ([bcce132](https://github.com/RAprogramm/telegram-webapp-sdk/commit/bcce132))
- [x] showPopup ([840ace1](https://github.com/RAprogramm/telegram-webapp-sdk/commit/840ace1))
- [x] showScanQrPopup ([840ace1](https://github.com/RAprogramm/telegram-webapp-sdk/commit/840ace1))
- [x] closeScanQrPopup ([840ace1](https://github.com/RAprogramm/telegram-webapp-sdk/commit/840ace1))
- [x] shareMessage ([4b10c98](https://github.com/RAprogramm/telegram-webapp-sdk/commit/4b10c98))
- [x] shareToStory ([4b10c98](https://github.com/RAprogramm/telegram-webapp-sdk/commit/4b10c98))
- [x] requestWriteAccess ([a098e00](https://github.com/RAprogramm/telegram-webapp-sdk/commit/a098e00))
- [x] requestContact ([d595540](https://github.com/RAprogramm/telegram-webapp-sdk/commit/d595540))
- [x] requestChat (Bot API 9.6)
- [x] enableVerticalSwipes ([8e60df3](https://github.com/RAprogramm/telegram-webapp-sdk/commit/8e60df3))
- [x] disableVerticalSwipes ([8e60df3](https://github.com/RAprogramm/telegram-webapp-sdk/commit/8e60df3))
- [x] hideKeyboard ([94ff585](https://github.com/RAprogramm/telegram-webapp-sdk/commit/94ff585))
- [x] downloadFile ([3092094](https://github.com/RAprogramm/telegram-webapp-sdk/commit/3092094))
- [x] readTextFromClipboard ([fd1c84e](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fd1c84e))
- [x] setEmojiStatus ([12cfbd0](https://github.com/RAprogramm/telegram-webapp-sdk/commit/12cfbd0))
- [x] requestEmojiStatusAccess ([12cfbd0](https://github.com/RAprogramm/telegram-webapp-sdk/commit/12cfbd0))
- [x] setHeaderColor ([58a73cb](https://github.com/RAprogramm/telegram-webapp-sdk/commit/58a73cb))
- [x] setBackgroundColor ([58a73cb](https://github.com/RAprogramm/telegram-webapp-sdk/commit/58a73cb))
- [x] setBottomBarColor ([58a73cb](https://github.com/RAprogramm/telegram-webapp-sdk/commit/58a73cb))
- [x] isVersionAtLeast ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] addToHomeScreen ([e709edb](https://github.com/RAprogramm/telegram-webapp-sdk/commit/e709edb))
- [x] checkHomeScreenStatus ([e709edb](https://github.com/RAprogramm/telegram-webapp-sdk/commit/e709edb))
- [x] enableClosingConfirmation ([8fe4dec](https://github.com/RAprogramm/telegram-webapp-sdk/commit/8fe4dec))
- [x] disableClosingConfirmation ([8fe4dec](https://github.com/RAprogramm/telegram-webapp-sdk/commit/8fe4dec))
- [x] isClosingConfirmationEnabled ([99a3cf2](https://github.com/RAprogramm/telegram-webapp-sdk/commit/99a3cf2))
- [x] requestFullscreen ([4364008](https://github.com/RAprogramm/telegram-webapp-sdk/commit/4364008))
- [x] exitFullscreen ([4364008](https://github.com/RAprogramm/telegram-webapp-sdk/commit/4364008))
- [x] lockOrientation ([4364008](https://github.com/RAprogramm/telegram-webapp-sdk/commit/4364008))
- [x] unlockOrientation ([4364008](https://github.com/RAprogramm/telegram-webapp-sdk/commit/4364008))
- [x] onEvent (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] offEvent (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))

## Objects

### BottomButton (Main & Secondary)
- [x] show ([7d524fd](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7d524fd))
- [x] hide ([7d524fd](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7d524fd))
- [x] setText ([7d524fd](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7d524fd))
- [x] onClick ([7d524fd](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7d524fd))
- [x] offClick ([7d524fd](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7d524fd))
- [x] enable ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] disable ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] showProgress ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] hideProgress ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] setParams ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] isVisible ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] isActive ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] isProgressVisible ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] hasShineEffect ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] iconCustomEmojiId (Bot API 9.5)
- [x] type (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] text (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] color (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] textColor (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))

### MainButton
- [x] show ([bcce132](https://github.com/RAprogramm/telegram-webapp-sdk/commit/bcce132))
- [x] hide ([f0a108d](https://github.com/RAprogramm/telegram-webapp-sdk/commit/f0a108d))
- [x] setText ([bcce132](https://github.com/RAprogramm/telegram-webapp-sdk/commit/bcce132))
- [x] onClick ([0a42d7b](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0a42d7b))
- [x] offClick ([0a42d7b](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0a42d7b))
- [x] enable ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] disable ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] showProgress ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] hideProgress ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] setParams ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] isVisible ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] isActive ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] isProgressVisible ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))

### SecondaryButton
- [x] setParams ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] position ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))

### BackButton
- [x] show ([bcce132](https://github.com/RAprogramm/telegram-webapp-sdk/commit/bcce132))
- [x] hide ([bcce132](https://github.com/RAprogramm/telegram-webapp-sdk/commit/bcce132))
- [x] onClick ([0a42d7b](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0a42d7b))
- [x] offClick ([0a42d7b](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0a42d7b))
- [x] isVisible (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))

### SettingsButton
- [x] show ([885be03](https://github.com/RAprogramm/telegram-webapp-sdk/commit/885be03))
- [x] hide ([885be03](https://github.com/RAprogramm/telegram-webapp-sdk/commit/885be03))
- [x] onClick ([885be03](https://github.com/RAprogramm/telegram-webapp-sdk/commit/885be03))
- [x] offClick ([885be03](https://github.com/RAprogramm/telegram-webapp-sdk/commit/885be03))
- [x] isVisible (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))

### HapticFeedback
- [x] impactOccurred ([9896d92](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9896d92))
- [x] notificationOccurred ([9896d92](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9896d92))
- [x] selectionChanged ([9896d92](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9896d92))

### Serverless
- [x] call ([713034a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/713034a))

### WebAppInitData
- [x] chat_join_request_query_id ([713034a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/713034a))

## Properties

- [x] initData (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] initDataUnsafe (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] version (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] platform (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] colorScheme (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] themeParams (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] isActive ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] isExpanded (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] viewportHeight (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] viewportStableHeight (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] headerColor (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] backgroundColor (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] bottomBarColor (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] isFullscreen ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] isOrientationLocked ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] isVerticalSwipesEnabled ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] safeAreaInset ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))
- [x] contentSafeAreaInset ([92abbf7](https://github.com/RAprogramm/telegram-webapp-sdk/commit/92abbf7))

## Sensors

### Accelerometer
- [x] start ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] stop ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] isStarted (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] x ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] y ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] z ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))

### Gyroscope
- [x] start ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] stop ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] isStarted (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] x ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] y ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] z ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))

### DeviceOrientation
- [x] start ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] stop ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] isStarted (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] absolute (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] alpha ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] beta ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))
- [x] gamma ([9428d51](https://github.com/RAprogramm/telegram-webapp-sdk/commit/9428d51))

### LocationManager
- [x] init ([10ca55c](https://github.com/RAprogramm/telegram-webapp-sdk/commit/10ca55c))
- [x] getLocation ([10ca55c](https://github.com/RAprogramm/telegram-webapp-sdk/commit/10ca55c))
- [x] openSettings ([10ca55c](https://github.com/RAprogramm/telegram-webapp-sdk/commit/10ca55c))
- [x] isInited (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] isLocationAvailable (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] isAccessRequested (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] isAccessGranted (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))

### BiometricManager
- [x] init ([8c34fbd](https://github.com/RAprogramm/telegram-webapp-sdk/commit/8c34fbd))
- [x] requestAccess ([8c34fbd](https://github.com/RAprogramm/telegram-webapp-sdk/commit/8c34fbd))
- [x] authenticate ([8c34fbd](https://github.com/RAprogramm/telegram-webapp-sdk/commit/8c34fbd))
- [x] updateBiometricToken ([8c34fbd](https://github.com/RAprogramm/telegram-webapp-sdk/commit/8c34fbd))
- [x] openSettings ([8c34fbd](https://github.com/RAprogramm/telegram-webapp-sdk/commit/8c34fbd))
- [x] isInited ([7a2555c](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7a2555c))
- [x] isBiometricAvailable ([7a2555c](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7a2555c))
- [x] biometricType (([fe0b40a](https://github.com/RAprogramm/telegram-webapp-sdk/commit/fe0b40a)))
- [x] isAccessRequested ([7a2555c](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7a2555c))
- [x] isAccessGranted ([7a2555c](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7a2555c))
- [x] isBiometricTokenSaved ([7a2555c](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7a2555c))
- [x] deviceId ([7a2555c](https://github.com/RAprogramm/telegram-webapp-sdk/commit/7a2555c))

## Storages

### CloudStorage
- [x] getItem ([ae2a302](https://github.com/RAprogramm/telegram-webapp-sdk/commit/ae2a302))
- [x] setItem ([ae2a302](https://github.com/RAprogramm/telegram-webapp-sdk/commit/ae2a302))
- [x] removeItem ([ae2a302](https://github.com/RAprogramm/telegram-webapp-sdk/commit/ae2a302))
- [x] getItems ([ae2a302](https://github.com/RAprogramm/telegram-webapp-sdk/commit/ae2a302))
- [x] removeItems ([ae2a302](https://github.com/RAprogramm/telegram-webapp-sdk/commit/ae2a302))
- [x] getKeys ([ae2a302](https://github.com/RAprogramm/telegram-webapp-sdk/commit/ae2a302))

### DeviceStorage
- [x] setItem ([0905616](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0905616))
- [x] getItem ([0905616](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0905616))
- [x] removeItem ([0905616](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0905616))
- [x] clear ([0905616](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0905616))

### SecureStorage
- [x] setItem ([0905616](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0905616))
- [x] getItem ([0905616](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0905616))
- [x] restoreItem ([0905616](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0905616))
- [x] removeItem ([0905616](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0905616))
- [x] clear ([0905616](https://github.com/RAprogramm/telegram-webapp-sdk/commit/0905616))

## Events

Every documented event can be subscribed to with `onEvent` / `offEvent`. The
events below the first table have no dedicated binding; their handler receives
the payload Telegram sends, as a `JsValue`.

### Typed bindings

| Event | Payload |
|-------|---------|
| `mainButtonClicked` | none |
| `backButtonClicked` | none |
| `settingsButtonClicked` | none |
| `writeAccessRequested` | `bool` granted flag |
| `contactRequested` | `bool` shared flag |
| `invoiceClosed` | status `String` |
| `popupClosed` | object `{ button_id: Option<String> }` |
| `qrTextReceived` | scanned text `String` |
| `clipboardTextReceived` | clipboard text `String` |
| `locationManagerUpdated` | none (Bot API 8.0) |
| `locationRequested` | none (Bot API 8.0) |
| `requestedChatSent` | none (Bot API 9.6) |
| `requestedChatFailed` | object `{ error: String }` (Bot API 9.6) |

### Other documented events

| Event | Payload |
|-------|---------|
| `activated` | none (Bot API 8.0) |
| `deactivated` | none (Bot API 8.0) |
| `themeChanged` | none |
| `viewportChanged` | object `{ isStateStable: bool }` |
| `safeAreaChanged` | none (Bot API 8.0) |
| `contentSafeAreaChanged` | none (Bot API 8.0) |
| `secondaryButtonClicked` | none (Bot API 7.10) |
| `scanQrPopupClosed` | none (Bot API 7.7) |
| `biometricManagerUpdated` | none (Bot API 7.2) |
| `biometricAuthRequested` | object `{ isAuthenticated: bool, biometricToken: Option<String> }` (Bot API 7.2) |
| `biometricTokenUpdated` | object `{ isUpdated: bool }` (Bot API 7.2) |
| `fullscreenChanged` | none (Bot API 8.0) |
| `fullscreenFailed` | object `{ error: String }` (Bot API 8.0) |
| `homeScreenAdded` | none (Bot API 8.0) |
| `homeScreenChecked` | object `{ status: String }` (Bot API 8.0) |
| `accelerometerStarted` | none (Bot API 8.0) |
| `accelerometerStopped` | none (Bot API 8.0) |
| `accelerometerChanged` | none, values via `Accelerometer.x/y/z` (Bot API 8.0) |
| `accelerometerFailed` | object `{ error: String }` (Bot API 8.0) |
| `deviceOrientationStarted` | none (Bot API 8.0) |
| `deviceOrientationStopped` | none (Bot API 8.0) |
| `deviceOrientationChanged` | none, values via `DeviceOrientation.alpha/beta/gamma` (Bot API 8.0) |
| `deviceOrientationFailed` | object `{ error: String }` (Bot API 8.0) |
| `gyroscopeStarted` | none (Bot API 8.0) |
| `gyroscopeStopped` | none (Bot API 8.0) |
| `gyroscopeChanged` | none, values via `Gyroscope.x/y/z` (Bot API 8.0) |
| `gyroscopeFailed` | object `{ error: String }` (Bot API 8.0) |
| `shareMessageSent` | none (Bot API 8.0) |
| `shareMessageFailed` | object `{ error: String }` (Bot API 8.0) |
| `emojiStatusSet` | none (Bot API 8.0) |
| `emojiStatusFailed` | object `{ error: String }` (Bot API 8.0) |
| `emojiStatusAccessRequested` | object `{ status: String }` (Bot API 8.0) |
| `fileDownloadRequested` | object `{ status: String }` (Bot API 8.0) |

## Remaining WebApp Features

The SDK currently covers the complete Telegram Mini Apps (WebApp) API 10.1
surface: the 9.6 method set plus `WebAppInitData.chat_join_request_query_id`
(Bot API 10.1) and the `Serverless` object introduced with Telegram Serverless
in October 2026. Bot API has since advanced to 10.5, but versions 10.2 through
10.5 introduced no new WebApp methods, fields, or events, so no additional
surface is pending. If you spot a gap, please open an issue so it can be
addressed quickly.
