# Native check

## Models (against crates/recorder/src/models.rs)

| Model | Bytes | SHA-256 | Pinned |
| --- | --- | --- | --- |
| English-39 | 43550795 | 4b5480aa1b14a7efc5b578ef176510970a898049671c3cd237285b3e3f6bfbfc | yes |
| English-74 | 81781811 | e9b4b7b81b8a28769e8aa9962aa39bb9f21b622cf6a63982e93f065ed5caf1c8 | yes |
| English-244 | 264477561 | 58fbe949992dafed917590d58bc12ca577b08b9957f0b3e0d7ee71b64bed3aa8 | yes |

## Writing down samples/jfk.wav (11 s)

### English-39
```
whisper_model_load: n_audio_ctx   = 1500
audio_ctx 0: 0.5 s:  And so my fellow Americans ask not what your country can do for you  ask what you can do for your country.
audio_ctx 678: 0.2 s:  And so my fellow Americans ask not what your country can do for you  ask what you can do for your country.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s
```

### English-74
```
whisper_model_load: n_audio_ctx   = 1500
audio_ctx 0: 1.0 s:  And so my fellow Americans, ask not what your country can do for you, ask what you can do for your country.
audio_ctx 678: 0.4 s:  And so my fellow Americans, ask not what your country can do for you, ask what you can do for your country.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.50s
```

### English-244
```
whisper_model_load: n_audio_ctx   = 1500
audio_ctx 0: 3.2 s:  And so, my fellow Americans, ask not what your country can do for you.  Ask what you can do for your country.
audio_ctx 678: 1.3 s:  And so, my fellow Americans, ask not what your country can do for you.  Ask what you can do for your country.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.72s
```
