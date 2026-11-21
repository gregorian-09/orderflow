# Loopback TLS fixtures

`ca.pem` and `server.p12` contain a self-signed certificate and its **test-only**
private identity. The PKCS#12 password is empty. Never use this identity for a
deployed service. Its SANs cover `localhost`, `127.0.0.1` and `::1`; tests explicitly
add the certificate as a trust root and also prove default-untrusted and wrong-host
rejection. Native TLS verification is never disabled.

The certificate was generated on 2026-11-21 with a 36,500-day validity window to
avoid fixture expiry during ordinary development. Regenerate only these test
artifacts with OpenSSL `req -x509 -newkey rsa:2048 -nodes`, the SANs above and
`basicConstraints=critical,CA:TRUE`, followed by `pkcs12 -export -passout pass:`.
The unencrypted intermediate PEM key stays outside the repository.
