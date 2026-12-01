# Window input for bench.py on Windows, through UI Automation.
param([string]$Command, [int]$Id, [string]$Arg = '')
$ErrorActionPreference = 'Stop'
# bench.py reads this output as strict UTF-8.
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class Input {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] public static extern short VkKeyScan(char c);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window, IntPtr pid);
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint from, uint to, bool attach);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr window);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("user32.dll", EntryPoint = "GetWindowThreadProcessId")] public static extern uint Owner(IntPtr window, out uint pid);
    [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint thread);
    [DllImport("user32.dll")] public static extern IntPtr LoadKeyboardLayout(string id, uint flags);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
    // The foreground's input queue lets another take the front.
    public static bool Front(IntPtr window) {
        uint ours = GetCurrentThreadId(), theirs = GetWindowThreadProcessId(GetForegroundWindow(), IntPtr.Zero);
        bool joined = theirs != 0 && theirs != ours && AttachThreadInput(ours, theirs, true);
        try {
            BringWindowToTop(window);
            SetForegroundWindow(window);
        } finally {
            if (joined) { AttachThreadInput(ours, theirs, false); }
        }
        return GetForegroundWindow() == window;
    }
}
"@
# Screen pixels, as UI Automation gives them.
[Input]::SetProcessDPIAware() | Out-Null
$A = [System.Windows.Automation.AutomationElement]

# A busy main thread answers UI Automation late.
function Window {
    $owner = New-Object System.Windows.Automation.PropertyCondition($A::ProcessIdProperty, $Id)
    $until = (Get-Date).AddSeconds(10)
    while (-not ($window = $A::RootElement.FindFirst('Children', $owner))) {
        if ((Get-Date) -gt $until) { throw "no window for process $Id in 10 s" }
        Start-Sleep -Milliseconds 100
    }
    $window
}
# Any of the app's windows: a dialog is its own.
function Named([string]$name) {
    $owner = New-Object System.Windows.Automation.PropertyCondition($A::ProcessIdProperty, $Id)
    $named = New-Object System.Windows.Automation.PropertyCondition($A::NameProperty, $name)
    foreach ($window in $A::RootElement.FindAll('Children', $owner)) {
        $found = $window.FindFirst('Descendants', $named)
        if ($found) { return $found }
    }
}
function Mine { $pid0 = [uint32]0; [Input]::Owner([Input]::GetForegroundWindow(), [ref]$pid0) | Out-Null; $pid0 -eq $Id }
# Input goes to the front window: it must be the app's.
function Ours {
    if (Mine) { return }
    $handle = [IntPtr](Window).Current.NativeWindowHandle
    # A console flashing up takes the front; take it back once.
    for ($try = 0; $try -lt 5 -and -not [Input]::Front($handle); $try++) { Start-Sleep -Milliseconds 100 }
    if (Mine) { [Console]::Error.WriteLine("drive: took the front back"); return }
    throw "process $Id lost the front to $(Holder); no input sent"
}
# The process owning the front window, by name and id.
function Holder {
    $pid0 = [uint32]0
    [Input]::Owner([Input]::GetForegroundWindow(), [ref]$pid0) | Out-Null
    "$((Get-Process -Id $pid0 -ErrorAction SilentlyContinue).ProcessName) ($pid0)"
}
# An input method would compose the keys; use US English.
function Plain {
    $window = [Input]::GetForegroundWindow()
    $thread = [Input]::GetWindowThreadProcessId($window, [IntPtr]::Zero)
    $us = [Input]::LoadKeyboardLayout('00000409', 1)
    if ([Input]::GetKeyboardLayout($thread) -eq $us) { return }
    # WM_INPUTLANGCHANGEREQUEST
    [Input]::PostMessage($window, 0x50, [IntPtr]::Zero, $us) | Out-Null
    for ($try = 0; $try -lt 40; $try++) {
        Start-Sleep -Milliseconds 50
        if ([Input]::GetKeyboardLayout($thread) -eq $us) { [Console]::Error.WriteLine("drive: switched process $Id to US English"); return }
    }
    throw "process $Id keeps input method $('{0:x}' -f [Input]::GetKeyboardLayout($thread).ToInt64()); no input sent"
}
# When the last input left, for bench.py to time from.
function Sent { $script:sent = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds() }
# SendKeys' journal hook drops keys on Windows 11.
function Key([byte]$vk, [bool]$up) {
    if (-not $up) { Ours; Plain; Sent }
    # Page and arrow keys are extended keys.
    $flags = $(if ($up) { 2 } else { 0 }) -bor $(if ($vk -ge 0x21 -and $vk -le 0x28) { 1 } else { 0 })
    [Input]::keybd_event($vk, 0, $flags, [UIntPtr]::Zero)
}
function Tap([byte]$vk) { Key $vk $false; Key $vk $true }
function ClickAt([int]$x, [int]$y) {
    [Input]::SetCursorPos($x, $y) | Out-Null
    Sent
    [Input]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
    [Input]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
}
function Click($element) {
    Ours
    $r = $element.Current.BoundingRectangle
    ClickAt ([int]($r.X + $r.Width / 2)) ([int]($r.Y + $r.Height / 2))
}

switch ($Command) {
    'lingering' {
        # This script's own command line holds the marker too.
        $found = Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -ne $PID -and $_.CommandLine -and $_.CommandLine.Contains($Arg) }
        if ($found) { 'yes' } else { 'no' }
    }
    'front' {
        $window = Window
        $handle = [IntPtr]$window.Current.NativeWindowHandle
        # Never a click: the title strip holds the app's controls.
        for ($try = 0; $try -lt 5 -and -not [Input]::Front($handle); $try++) { Start-Sleep -Milliseconds 200 }
        Start-Sleep -Milliseconds 200
        if ([Input]::GetForegroundWindow() -ne $handle) { throw "process $Id did not come to the front; $(Holder) holds it" }
    }
    'type' {
        foreach ($c in $Arg.ToCharArray()) {
            $scan = [Input]::VkKeyScan($c)
            $shift = ($scan -band 0x100) -ne 0
            if ($shift) { Key 0x10 $false }
            Tap ([byte]($scan -band 0xff))
            if ($shift) { Key 0x10 $true }
            Start-Sleep -Milliseconds 20
        }
    }
    'enter' { Tap 0x0D }
    'key' {
        $named = @{ pagedown = 0x22; pageup = 0x21; tab = 0x09; escape = 0x1B; space = 0x20; backspace = 0x08
            left = 0x25; up = 0x26; right = 0x27; down = 0x28; f5 = 0x74; n = 0x4E; p = 0x50 }
        if (-not $named.ContainsKey($Arg)) { throw "no key named $Arg" }
        Tap $named[$Arg]
    }
    'tab' {
        # A real press on the strip's tab, never Invoke.
        $item = New-Object System.Windows.Automation.PropertyCondition($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::TabItem)
        $named = New-Object System.Windows.Automation.PropertyCondition($A::NameProperty, $Arg)
        $element = (Window).FindFirst('Descendants', (New-Object System.Windows.Automation.AndCondition($item, $named)))
        if (-not $element) { throw "no tab named $Arg" }
        Click $element
    }
    'chord' {
        # powershell -File reads a leading '-' as a parameter.
        $named = @{ 'plus' = 0xBB; 'minus' = 0xBD; 'tab' = 0x09; 'home' = 0x24; 'end' = 0x23 }
        Key 0x11 $false
        Tap ([byte]$(if ($named.ContainsKey($Arg)) { $named[$Arg] } else { [char]$Arg.ToUpper() }))
        Key 0x11 $true
    }
    'rect' {
        $r = (Window).Current.BoundingRectangle
        "$([int]$r.X),$([int]$r.Y),$([int]$r.Width),$([int]$r.Height)"
    }
    'hover' {
        # The pointer onto a named control's centre, no press.
        Ours
        $element = Named $Arg
        if (-not $element) { throw "no control named $Arg" }
        $r = $element.Current.BoundingRectangle
        [Input]::SetCursorPos([int]($r.X + $r.Width / 2), [int]($r.Y + $r.Height / 2)) | Out-Null
    }
    'park' {
        # A pointer resting on the window feeds it moves.
        $r = (Window).Current.BoundingRectangle
        $x = $(if ($r.X -gt 20) { $r.X - 10 } else { $r.X + $r.Width + 10 })
        [Input]::SetCursorPos([int]$x, [int]($r.Y + $r.Height / 2)) | Out-Null
    }
    'middle' {
        Ours
        $r = (Window).Current.BoundingRectangle
        ClickAt ([int]($r.X + $r.Width / 2)) ([int]($r.Y + $r.Height / 2))
    }
    'wheel' {
        # Ctrl and the wheel: n<notches>, at the middle or @x,y.
        $notches, $at = $Arg.TrimStart('n').Split('@')
        $r = (Window).Current.BoundingRectangle
        if ($at) { $x, $y = $at.Split(',') } else { $x, $y = ($r.X + $r.Width / 2), ($r.Y + $r.Height / 2) }
        [Input]::SetCursorPos([int]$x, [int]$y) | Out-Null
        Key 0x11 $false
        $delta = [BitConverter]::ToUInt32([BitConverter]::GetBytes([int32]([int]$notches * 120)), 0)
        [Input]::mouse_event(0x0800, 0, 0, $delta, [UIntPtr]::Zero)
        Start-Sleep -Milliseconds 50
        Key 0x11 $true
    }
    'scroll' {
        # The wheel alone: n<notches>,<ms between>, at the middle.
        Ours
        $notches, $pace = $Arg.TrimStart('n').Split(',')
        $r = (Window).Current.BoundingRectangle
        [Input]::SetCursorPos([int]($r.X + $r.Width / 2), [int]($r.Y + $r.Height / 2)) | Out-Null
        $step = if ([int]$notches -gt 0) { -120 } else { 120 }
        $delta = [BitConverter]::ToUInt32([BitConverter]::GetBytes([int32]$step), 0)
        Sent
        foreach ($n in 1..[Math]::Abs([int]$notches)) {
            [Input]::mouse_event(0x0800, 0, 0, $delta, [UIntPtr]::Zero)
            Start-Sleep -Milliseconds ([int]$pace)
        }
    }
    'shot' {
        Add-Type -AssemblyName System.Drawing
        $r = (Window).Current.BoundingRectangle
        $image = New-Object System.Drawing.Bitmap([int]$r.Width, [int]$r.Height)
        $drawn = [System.Drawing.Graphics]::FromImage($image)
        $drawn.CopyFromScreen([int]$r.X, [int]$r.Y, 0, 0, $image.Size)
        $image.Save($Arg, [System.Drawing.Imaging.ImageFormat]::Png)
        $drawn.Dispose(); $image.Dispose()
    }
    'press' {
        $element = Named $Arg
        if (-not $element) { throw "no control named $Arg" }
        $invoke = $null
        if ($element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$invoke)) { Sent; $invoke.Invoke() } else { Click $element }
    }
    'shows' { if (Named $Arg) { 'yes' } else { 'no' } }
    'click' {
        # A real click on the button, not its same-named tooltip.
        $button = New-Object System.Windows.Automation.PropertyCondition($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)
        $named = New-Object System.Windows.Automation.PropertyCondition($A::NameProperty, $Arg)
        $element = (Window).FindFirst('Descendants', (New-Object System.Windows.Automation.AndCondition($button, $named)))
        if (-not $element) { throw "no button named $Arg" }
        Click $element
    }
    'named' {
        # Each element whose name matches $Arg: name|x,y,w,h.
        foreach ($element in (Window).FindAll('Descendants', [System.Windows.Automation.Condition]::TrueCondition)) {
            $name = $element.Current.Name
            if ($name -match $Arg) {
                $r = $element.Current.BoundingRectangle
                "$name|$([int]$r.X),$([int]$r.Y),$([int]$r.Width),$([int]$r.Height)"
            }
        }
    }
    'field' {
        $edit = New-Object System.Windows.Automation.PropertyCondition($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Edit)
        $until = (Get-Date).AddSeconds(10)
        while (-not ($field = (Window).FindFirst('Descendants', $edit))) {
            if ((Get-Date) -gt $until) { throw "no text field in process $Id in 10 s" }
            Start-Sleep -Milliseconds 100
        }
        Click $field
    }
    'values' {
        $edit = New-Object System.Windows.Automation.PropertyCondition($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Edit)
        foreach ($field in (Window).FindAll('Descendants', $edit)) {
            $value = $null
            if ($field.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$value)) { "value $($value.Current.Value)" }
        }
    }
    'machine' {
        $cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1)
        $os = Get-CimInstance Win32_OperatingSystem
        $memory = (Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory
        $gpu = (Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name }) -join ', '
        "$($cpu.Name.Trim())|$($cpu.NumberOfLogicalProcessors)|$memory|$gpu|$($os.Caption) $($os.Version)"
    }
    default { throw "unknown command $Command" }
}
if ($script:sent) { "sent $($script:sent)" }
