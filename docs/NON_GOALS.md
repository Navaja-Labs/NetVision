# Non-goals — what NetVision will not do

NetVision is a defensive visibility and inventory project. The following capabilities are explicitly excluded from the project's purpose and will not be implemented as product features.

## No hacking or unauthorized access

NetVision will not:
- Break into Wi-Fi networks or devices.
- Guess, crack, dump, or steal passwords, keys, tokens, or credentials.
- Bypass login screens, access controls, pairing, or authorization.
- Exploit vulnerabilities or automate compromise of devices.
- Provide payloads, exploit chains, shell access, or remote command execution.
- Install malware, backdoors, implants, persistence, or covert agents.
- Hide activity, evade monitoring, or disguise the source of traffic.
- Perform denial-of-service, flooding, Wi-Fi deauthentication, jamming, or disruption.
- Conduct man-in-the-middle interception or capture private message contents.
- Steal sessions, impersonate users, or perform phishing.
- Extract private data from devices or accounts.
- Scan arbitrary public IP ranges or networks without permission.

## No offensive security toolkit

NetVision is not intended to become a penetration-testing suite, exploit framework, password auditor, packet interception suite, vulnerability weaponizer, or remote administration tool.

## What may be supported instead

- Read-only local interface and route information.
- Inventory of devices visible through authorized local network sources.
- Passive Wi-Fi metadata provided by the user's own adapter and operating system.
- Conservative, opt-in discovery limited to an explicitly authorized local scope, if later justified.
- Basic connectivity diagnostics that do not attempt to bypass security.
- Presence/status checks using documented protocols and legitimate permissions.

## Enforcement in design and review

New features must be reviewed against this document. A feature that requires stealth, credential attacks, exploitation, unauthorized access, interception of private content, or disruption must be rejected rather than added behind a setting or hidden mode.
