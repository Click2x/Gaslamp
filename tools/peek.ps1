# SPDX-License-Identifier: GPL-3.0-or-later
# Saves what our own window shows, frame included and nothing else of the screen: tools/peek.ps1 out.png [-Full] [-Close]
# -Full: presses F11 in it first (a message to our window only). -Close: closes it afterwards, as its X does.
# A game started with Play.cmd is left alone unless -Play is given.
param([string]$Out, [switch]$Full, [switch]$Close, [switch]$Play)
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public class W { public struct R { public int l, t, r, b; }
[DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string n);
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out R r);
[DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr w, out int id);
[DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr w, IntPtr dc, uint f);
[DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr w, uint m, IntPtr a, IntPtr b);
[DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v); }
'@
[void][W]::SetProcessDpiAwarenessContext([IntPtr]-4)
$w = [W]::FindWindowW('bb-port', [NullString]::Value)
if ($w -eq [IntPtr]::Zero) { 'no window'; exit 1 }
$id = 0; [void][W]::GetWindowThreadProcessId($w, [ref]$id)
if ((Get-Process -Id $id).Path -like '*\play\*' -and -not $Play) { 'somebody plays; left alone'; exit 1 }
if ($Full) { [void][W]::PostMessageW($w, 0x100, [IntPtr]0x7a, [IntPtr]0); Start-Sleep 1 }
$r = New-Object W+R; [void][W]::GetWindowRect($w, [ref]$r)
$b = New-Object Drawing.Bitmap ($r.r - $r.l), ($r.b - $r.t)
$g = [Drawing.Graphics]::FromImage($b); $dc = $g.GetHdc(); [void][W]::PrintWindow($w, $dc, 2); $g.ReleaseHdc($dc)
$b.Save($Out); "$($b.Width) x $($b.Height) at $($r.l), $($r.t)"
if ($Close) { [void][W]::PostMessageW($w, 0x10, [IntPtr]0, [IntPtr]0) }
