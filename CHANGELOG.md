# Changelog

All notable changes to OxMCP are listed here, newest first.

## [0.4.1](https://github.com/anatolykoptev/oxmcp/compare/v0.4.0...v0.4.1) (2026-12-10)


### Added

* **ioctl:** save a result larger than 16 KiB to a file and print its path and head ([#52](https://github.com/anatolykoptev/oxmcp/issues/52)) ([80f9afc](https://github.com/anatolykoptev/oxmcp/commit/80f9afcb29409dfde2fbf5fbe82edf1ba2a5ad7b))
* **search:** rank multi-word matches and print a one-line description ([#51](https://github.com/anatolykoptev/oxmcp/issues/51)) ([5ac8b33](https://github.com/anatolykoptev/oxmcp/commit/5ac8b33966921232bb301151bba03c9cb45d102a))


### Fixed

* **vfs:** keep the mount up when a server fails to start ([#44](https://github.com/anatolykoptev/oxmcp/issues/44)) ([8ef45e6](https://github.com/anatolykoptev/oxmcp/commit/8ef45e6d3b6ef2fc2bda3445cec586cad217e957))
* **vfs:** mount a server that answers an older protocol version ([#47](https://github.com/anatolykoptev/oxmcp/issues/47)) ([e56df79](https://github.com/anatolykoptev/oxmcp/commit/e56df79bc1afa7c6f8c28ff17ca483dea5cb1461))


### Changed

* answer every filesystem call from one catalog snapshot ([#12](https://github.com/anatolykoptev/oxmcp/issues/12)) ([0debd6e](https://github.com/anatolykoptev/oxmcp/commit/0debd6e833485755cd4b19f31754f45d2075291f))


### Documentation

* public repo standard and contributing rules ([#15](https://github.com/anatolykoptev/oxmcp/issues/15)) ([74b2735](https://github.com/anatolykoptev/oxmcp/commit/74b27356a5f2ff07cd412b2032a48a4c23509796))
* rewrite the README around the demo, the token measurement and the roadmap ([#42](https://github.com/anatolykoptev/oxmcp/issues/42)) ([7199abb](https://github.com/anatolykoptev/oxmcp/commit/7199abbd246c563bd2807199ef08cb356e6a6546))

## [0.4.0](https://github.com/anatolykoptev/oxmcp/compare/v0.3.2...v0.4.0) (2026-12-09)


### ⚠ BREAKING CHANGES

* one oxmcp binary, rename to OxMCP, attribute upstreams ([#9](https://github.com/anatolykoptev/oxmcp/issues/9))

### Added

* unify timeout and filter flags; keep --tool-timeout and --exclude-tool as deprecated aliases ([#7](https://github.com/anatolykoptev/oxmcp/issues/7)) ([0f88db2](https://github.com/anatolykoptev/oxmcp/commit/0f88db2abdc1c4519322c67b0ad35fc1cb920735))


### Fixed

* recover the HTTP session after a server restart without replaying a call ([#11](https://github.com/anatolykoptev/oxmcp/issues/11)) ([891da40](https://github.com/anatolykoptev/oxmcp/commit/891da40bdc483e10de8ca587e2b72556eccca94f))


### Changed

* one oxmcp binary, rename to OxMCP, attribute upstreams ([#9](https://github.com/anatolykoptev/oxmcp/issues/9)) ([36422a7](https://github.com/anatolykoptev/oxmcp/commit/36422a75699d68491a41af9534fb5f5c727d6cd1))
