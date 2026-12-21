# FAQ

## Is NetVision a hacking tool?

No. It is a defensive network visibility and inventory project. It will not include password attacks, exploitation, unauthorized access, stealth, interception, or disruption features. See NON_GOALS.md.

## Can it show every device connected to my router?

Not necessarily. Visibility depends on router access, network segmentation, client isolation, device sleep state, and what local protocols expose. An honest result may be incomplete.

## Can an IP scan tell me whether a Wi-Fi network uses 2.4 or 5 GHz?

No. Radio band and channel information come from the wireless adapter/OS or an authorized router interface, not from an IP address scan.

## Can NetVision identify the exact model of every device?

No. Vendor and hostname clues are imperfect. NetVision will show evidence and confidence rather than invent exact model names.

## Will it work on Linux and Windows?

Those are planned targets. Linux is the first implementation target; Windows support follows through separate platform adapters.

## Will there be an Android app?

It is planned after the Rust core and platform interfaces are stable.

## Will it control my PS4?

The initial goal is presence/status visibility. Any further integration depends on documented protocols and legitimate authorization. Bypassing console protections is explicitly out of scope.

## Does it upload my network data?

The design goal is local-first operation with no telemetry or cloud upload by default.
