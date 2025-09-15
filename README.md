# shellpipe

Have you ever been asked to `curl https://... | bash`? This pattern is risky, but I bet you don't inspect whatever is downloaded!

Well now you don't have to.

```bash
curl https://github.com/simonrw/shellpipe/blob/main/test.sh | shellpipe | sh
```

This prints the script, and asks for confirmation before executing it so you can vet it for yourself.

## Developing

This code is written in Rust, so uses `cargo`.
