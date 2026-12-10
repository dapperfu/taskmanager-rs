# Packaging

`make deb` runs `packaging/build-deb.sh`. The filename follows `.cursor/rules/packaging.mdc`:

`rust-task-manager[-<tag>]~git<YYYYMMDD>.<12-hex>[.dirty].deb`

The Debian `Version` is `0.1.0~git<date>.<hash>` for an untagged commit, or the tag without a leading `v` when that exact commit is tagged and the tree is clean. A dirty tree appends `.dirty` and omits the tag.

Runtime dependencies come from `dpkg-shlibdeps` when that tool is installed. The package does not set setuid or capabilities.

`make test-package` inspects the built `.deb`. Installing, upgrading, removing, and purging it requires a disposable VM and is not done on the development host.
