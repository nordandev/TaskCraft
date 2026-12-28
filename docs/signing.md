<!-- Made by Nordan -->
# TaskCraft release signatures

The [TaskCraft public key](../packaging/taskcraft-release-key.asc) belongs to `Nordan Dev (TaskCraft releases)`. This Ed25519 key expires on 27 December 2028. Its full fingerprint is

```text
D791 23A3 EF6F A02F 09EC  92B8 136C 2C2E D6FD B18A
```

## Verify a download

Use GnuPG with [`--assert-signer` support](https://www.gnupg.org/documentation/manuals/gnupg/Operational-GPG-Commands.html). On Windows you can run these commands in Git Bash if you have Git for Windows.

1. Download the package and its matching `.asc` file from the same release. Save the public key as `taskcraft-release-key.asc` in the same folder. Open a terminal there.
2. Run `gpg --show-keys --with-fingerprint taskcraft-release-key.asc`. Compare the full fingerprint with a copy you trust from an independent source. Stop if they differ.
3. Run `gpg --import taskcraft-release-key.asc`. If the import succeeds, verify the signature against the exact file you downloaded.

For TaskCraft 1.2.0, run the command for your Linux download.

```sh
gpg --assert-signer D79123A3EF6FA02F09EC92B8136C2C2ED6FDB18A --verify TaskCraft-1.2.0-linux-x86_64.AppImage.asc TaskCraft-1.2.0-linux-x86_64.AppImage
gpg --assert-signer D79123A3EF6FA02F09EC92B8136C2C2ED6FDB18A --verify TaskCraft-1.2.0-linux-x86_64.tar.gz.asc TaskCraft-1.2.0-linux-x86_64.tar.gz
```

For other versions, change both filenames to match the release. Stop if verification fails or the signature is missing.

OpenPGP verification is manual. TaskCraft's updater checks the SHA-256 digest from GitHub. Windows uses Authenticode for its publisher prompt, so a separate `.asc` file does not change that prompt.

## Sign a release

The Release workflow publishes packages, notices and checksums. It does not create OpenPGP signatures. Keep the private key in the local GnuPG keyring on the signing computer. Store an encrypted backup of the private key and revocation certificate offline and keep the passphrase separately. Keep these out of Git, CI and test VMs.

1. Follow the [release checklist](RELEASE-CHECKLIST.md#publish). Download the `release` artifact for the approved tag into a clean `dist/` directory. Compare every published file with that artifact and its GitHub digest before signing.
2. From the repository root, use Node.js and GnuPG to sign the AppImage and archive. Replace the version in both commands when signing a later release.

   ```sh
   node packaging/sign.mjs dist/TaskCraft-1.2.0-linux-x86_64.AppImage
   node packaging/sign.mjs dist/TaskCraft-1.2.0-linux-x86_64.tar.gz
   ```

   On Windows the script prefers GnuPG from Git for Windows. Enter the passphrase in the GnuPG prompt when asked. For a local secret manager that supplies the passphrase through a pipe, set `TASKCRAFT_SIGN_STDIN=1` for that command only. Never put the passphrase on the command line.

3. Check that the script reports success for every file. It selects the key by fingerprint, creates a detached signature and verifies it before saving the adjacent `.asc` file. It refuses to overwrite an existing signature. If a file changes, test it again and sign the new bytes in a clean directory.
4. After publication approval, attach both signatures and `taskcraft-release-key.asc` to the same release. Download the signatures and verify them against the published files. Leave the original packages and checksum list unchanged.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](../README.md#current-support).
