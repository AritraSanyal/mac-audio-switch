# Mac Audio Switch Thingy

A cli with `Rust`, which will help me switch and manage audio output with though
terminal. I was going to note down if something like this is already there or
not and yes there are but none of those are actively or recently managed so lets
get into work. Also I am not gonna look into someone else's code this is gonna
be mine and my code only.

---

## Whats my problem?

I have a speaker connected to my doc and a IEM with a aux extender to my mac.
Normally why working in my desk, i really do not use my mouse for anything, so
to switch between my external speaker, internal speaker and my IEM I have to use
my mouse and toggle through 2 dropdown menu which i dont like... mainly the
mouse part, i was searching for some terminal tool for this and the only one for
mac is like 12 year old and is no longer maintained and may be had some problem
with discovering airpod connections. So i was thinking for build one my self and
in rust.

---

## What will it have?

Its functionality is simple. It will **discover**, **show** and **switch**
through and among the audio options available. Both inclusive of internal and
external wired and bluetooth.

One more fuction would be nice but this can come up later is to able to control
individual audio outputs of apps or something. _But i think this is better to be
handled later._

---

## How does mac internally detect and change its audio?

Discovering, tracking and switching audio devices in **macOS** is done through a
central backgorund daemon called `coreaudiod` and the **Core Audio Hardware
Abstraction Layer (HAL)**.

![6a7bdc5d](./diagrams/mac-audio-switch-6a7bdc5d.svg)

<details>
<summary>D2 source</summary>

```d2
direction: down
a: Spotify
b: Browser
c: This cli
d: Core Audio Framework [HAL C API]
e: `coreaudiod`


a -> d
b -> d
c -> d

d -> e : IPC via Mach/XPC

e <-> "Built-in 3.5mm"
e <-> Dock Speaker
e <-> Bluetooth/Airpods

```

</details>

Apps _never_ talks to speaker, dock or vluetooth chip directly. Every app talks
to `coreauidod` (a shingle system daemon managed by `launchd`). It:

- Loads audio drivers (actually user-space plugins called _AudioServerPlugIns_)
- Tracks every connected input/output devices and notifies listeners when
  something is plugged in or disconnedcted.
- Mixes audio from all apps into one stream per output devie.
- Keeps track of **default** devices

### About this `coreaudiod`

`coreaudiod` doesn't have just one default device-it has three:

1. **Default Output**(`kAudioHardwarePropertyDefaultOutputDevie`) -> normall app
   audio (Spotify, browser, games).
2. **Default System Output**(`kAudioHardwarePropertyDefaultSystemOutputDevie`)
   -> alert chimes and notification sounds.
3. **Default Input**(`kAudioHardwarePropertyDefaultInputDevie`) -> microphones.

When switching audio from macOS Control Center, it changes Default Output (and
usually System Output isn't changed separately unless you pic it in System
Settings). In this cli, it is to be decided whether to switch just Default
Output or Both

### About HAL

The **Hardware abstraction Layer (HAL)** inside `CoreAudio.framework` models
everything as an **Audio Object** with a `u32` ID (`AudioObjectID`):

- **The System Object (`kAudioObjectSystemObject`, ID `1`)** -> the root of
  everything. Can ask it for the list of all devices, or to get/set the default
  output device.

- **Device Objects (arbitrary `u32` IDs like `64`, `78`, `102`)** -> your dock
  speaker, internal speaker, IEM, AirPods, etc. THese IDs are not permanent
  across reboots or unplug/replug. They are to be discoverd live by ID and match
  by name or UID.

### How to interact with Audio Object

To read or write anything on a Auido Object, you pass a **3-field address
struct** called `AudioObjectPropertyAddress`:

1. `mSelector` -> what you want (eg, `Devices`, `DeviceName`,
   `DefaultOutputDevice`, `StreamConfiguration`).
2. `mScope` -> which direction (`Global`, `Input`, or `Output`).
3. `mElement` -> which channel/sub-element (`0`/`Main` for device-wide
   properties)

   So, in plain English, a HAL query literally reads like:

   > "On **Object** `System (1)`, give me **Selector** `DefaultOutputDevices`,
   > in **Scope** `Global`, **Element** `Main`."

### The problematic part

Because HAL is a C API and doesn't know how big a result is ahead of time (for
example, how many devies are connected), reading a property is always two calls:

1. `AudioObjectGetPropertyDataSize(...)` -> returns the byte size.
2. Allocate a buffer of that size (in Rust, a Vec).
3. `AudioObjectGetPropertyData(...)` -> fills that buffer or Vec.

And switching the output device is just one call:

- `AudioObjectSetPropertyData(...)` on `kAudioObjectSystemObject` with
  `kAudioHardwarePropertyDefaultOutputDevice` and a pointer to the target
  device's `AudioObjectID`.

## What to do now?????

l
