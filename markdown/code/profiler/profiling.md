a button to toggle some debug menu ui I guess.

can be enable with some debug key (configurable in the engine, F7 by default to toggle it.)

Should expose similar api than the web one 
- toggle see fps 
- display the alloc cpu/gpu/memory info... 
check the texture pages, the timeline, some draw stat, enable/disable wireframe with wireframe param.
- also take a screenshoot (still in the diagnostic folder).

For every element it should be possible to configure it if you also see them while the debug menu is not show.


# draft don't use it / don't take it into consideration





Expose the ui draw order/api.
Ui should be able to iterate over ui (itself?)





Key	Common Function
F1	Opens the Help menu in most applications
F2	Renames the selected file or folder in File Explorer
F3	Opens the search bar in File Explorer
F4	Selects the File Explorer address bar; in dialog boxes, expands the active list (Alt+F4 closes the current window)
F5	Refreshes the current window or webpage
F6	Cycles through UI elements in a window or on the desktop
F7	Varies by program; Microsoft Word commonly uses it for spell check
F8	Varies by program; no unified system-level action in Windows
F9	Varies by program; no unified system-level action in Windows
F10	Activates the menu bar in the current program (Shift+F10 opens the right-click context menu)
F11	Maximizes/restores File Explorer window; most browsers use it to toggle full-screen mode
F12	Varies by program; for example, Word opens "Save As"

Unity (URP Rendering Debugger): In Play mode or Development builds, press LeftCtrl + Backspace (macOS: LeftCtrl + Delete). On consoles, press L3 + R3 simultaneously; on mobile, double-tap with three fingers.

Godot: Debugger step/continue uses F10 / F11 / F12, but this is an editor shortcut, not an in-game overlay.

RuntimeUnityEditor (Unity third-party tool): Press F12 in-game to bring up the window.