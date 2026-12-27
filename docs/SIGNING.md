# Signing

Release binaries are signed with cosign (key pair held by the maintainer,
public key in `cosign.pub`). Verify:

```bash
cosign verify-blob --key cosign.pub --bundle taiwan-water-hub.bundle taiwan-water-hub
sha256sum -c SHA256SUMS.txt
```
