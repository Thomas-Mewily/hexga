# How to compile for Android

The app of [`examples/android`](examples/android) is a small one to start from. Run the commands from its folder:

```sh
cd experimental/hexga_engine/examples/android
```

It has two pages: *Gestures*, cards on a map to drag with one finger, and to zoom and rotate with two ([`gestures.rs`](examples/android/src/gestures.rs)),
and *Ui*, the widgets of the ui ([`widgets.rs`](examples/android/src/widgets.rs)).

It also runs on desktop, with `cargo run`: the left button of the mouse drags, the right one rotates, the wheel zooms.

## Setup (once)

1. Install [Android Studio](https://developer.android.com/studio). In *Settings > Languages & Frameworks > Android SDK*:
   - *SDK Platforms*: Android 15 (API 35), the `target_sdk_version` of the app.
   - *SDK Tools*: *Android SDK Build-Tools*, *Android SDK Platform-Tools* and *NDK (Side by side)*.
2. Install the target of the phones, and the tool that makes the `.apk`:

   ```sh
   rustup target add aarch64-linux-android
   cargo install --locked cargo-apk
   ```

3. Say where they are. Replace the version of the NDK by yours (the name of the folder in `Sdk/ndk`).

   Windows (PowerShell):

   ```powershell
   $env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
   $env:ANDROID_NDK_ROOT = "$env:ANDROID_HOME\ndk\27.2.12479018"
   $env:JAVA_HOME = "C:\Program Files\Android\Android Studio\jbr"
   $env:PATH = "$env:JAVA_HOME\bin;$env:ANDROID_HOME\platform-tools;$env:PATH"
   ```

   Linux:

   ```sh
   export ANDROID_HOME="$HOME/Android/Sdk"
   export ANDROID_NDK_ROOT="$ANDROID_HOME/ndk/27.2.12479018"
   export JAVA_HOME="$HOME/android-studio/jbr"
   export PATH="$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$PATH"
   ```

   They are for this terminal only: write them in your environment variables to keep them.

## 1. Prepare the phone

- *Settings > About phone*: touch *Build number* 7 times, it unlocks the developer options.
- *Settings > System > Developer options*: enable *USB debugging*.
- Plug it, and accept the computer on its screen. `adb devices` shows it.

## 2. Run it on the phone

```sh
cargo apk run --lib
```

It builds the app, installs it, opens it, and shows its logs (`Ctrl + C` to stop).

Only make the `.apk`, to copy it on a phone: `cargo apk build --lib`. It is written in `target/debug/apk/`.

## 3. Read the logs

The console of the app (`println!`, the logs, a panic) goes in the logs of the phone:

```sh
adb logcat -s RustStdoutStderr
```

## Without a phone: the emulator

It emulates another processor. In Android Studio, *Device Manager* creates a phone (`x86_64`) and starts it. Then:

```sh
rustup target add x86_64-linux-android
cargo apk run --lib --target x86_64-linux-android
```

## Your own game

Android doesn't run a program: it loads a library, and calls `android_main` in it. `#[hexga_engine::main]` makes this function,
but it must be in a library:

- Put your game in `src/lib.rs`, with a public main function:

  ```rust
  #[hexga_engine::main("My game")]
  pub async fn main() {
      // ...
  }
  ```

- Keep a `src/main.rs`, to run it on desktop and on the web:

  ```rust
  fn main() {
      let _ = my_game::main();
  }
  ```

- Add to its `Cargo.toml` (see [the one of the example](examples/android/Cargo.toml)):

  ```toml
  [lib]
  crate-type = ["cdylib", "rlib"]

  [package.metadata.android]
  package = "com.my_name.my_game" # the unique name of the app
  build_targets = ["aarch64-linux-android"]

  [package.metadata.android.sdk]
  min_sdk_version = 26
  target_sdk_version = 35

  [package.metadata.android.application]
  label = "My game"
  theme = "@android:style/Theme.DeviceDefault.NoActionBar"

  [package.metadata.android.application.activity]
  config_changes = "orientation|screenSize|smallestScreenSize|screenLayout|keyboard|keyboardHidden|navigation|uiMode|density|locale|layoutDirection|fontScale"
  exported = true
  # orientation = "landscape"
  ```

  Without `config_changes`, the app closes when the phone is turned.

- Write `version = "0.1.0"` and `edition = "2024"` in it: `cargo-apk` doesn't read the ones of a workspace. If your game is in a
  workspace and it can't be read (*the specified path was not found*), make it a workspace of its own: add an empty `[workspace]`.

### Assets

The files next to your `Cargo.toml` are not on the phone. As on the web, embed them at the start of `main` with
`wasm_embbed_dir!`, then load them like on desktop:

```rust
wasm_embbed_dir!("asset");
let hero = Texture::load("asset/hero").expect("failed to read the hero");
```

They are written in the private folder of the app, which is its current directory: you can also save files there.

### Permissions

The app can't use the network without asking for it:

```toml
[[package.metadata.android.uses_permission]]
name = "android.permission.INTERNET"
```

## Release

Sign it with your own key. Create it once, and keep it: an update of the app must be signed with the same key.

```sh
keytool -genkey -v -keystore my_key.keystore -keyalg RSA -keysize 2048 -validity 10000 -alias my_key
```

```toml
[package.metadata.android.signing.release]
path = "my_key.keystore"
keystore_password = "the password"
```

```sh
cargo apk build --lib --release
```

- Don't commit the key nor its password. Instead of the `Cargo.toml`, they can be in the variables `CARGO_APK_RELEASE_KEYSTORE` (the
  path) and `CARGO_APK_RELEASE_KEYSTORE_PASSWORD`.
- The Play Store wants a `.aab`, not an `.apk`: `cargo-apk` doesn't make it. The `.apk` can be installed directly, or shared on
  another website.

## What is different on Android

- Fullscreen (`CurrentWindow.set_fullscreen(true)`) hides the bar at the top.
- There is no dialog to open or save a file: `Native.open_file` answers that nothing was picked.
- The clipboard is not supported.
- The keyboard of the phone opens for the texts of the ui. For your own: `CurrentWindow.show_screen_keyboard(true)`.
