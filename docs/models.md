# Models

`label` and the recipe example ask `qwen4-35b-a3b` by default: Qwen4-35B-A3B,
a mixture of experts that uses about 3B of its weights for each token. Before
it, the default was `nvidia/nemotron-3-nano-4b`. This page compares the two on
the job-postings [example](examples.md).

## Loading the default

Download `unsloth/Qwen4-35B-A3B-GGUF` in LM Studio, quantization `UD-Q4_K_S`
(34 GB). The file has the model's MTP draft head: it guesses the next tokens
and the model checks them, so answers come faster and are just as good.

If the model isn't loaded, `label` loads it with MTP, its full context of
1,048,576 tokens, and room for a batch of answers at a time. That takes about
69 GB of memory. A model without a draft head, such as
`nvidia/nemotron-3-nano-4b`, is loaded without MTP.

`label` uses a model that is already loaded as it is. To load it ahead of time
the way `label` does:

```
lms load qwen4-35b-a3b --speculative-draft-mtp -c 1048576 --parallel 4
```

`--parallel` should match `label`'s `--batch`.

## Speed and quality

100 English postings from the job-postings example, on an ASUS Ascent GX10
(NVIDIA GB10, 128 GB), 4 texts at a time, with the same questions. In the
first three runs, each model was loaded by hand with its full context, the one
with MTP drafting 2 tokens at a time, and `label` waited for all 4 answers
before asking about the next 4. In the last, `label` loaded the model itself,
with its full context and LM Studio's default of 3 draft tokens, and asked
about the next text as soon as an answer arrived.

|                                                | `nemotron-3-nano-4b` | `qwen4-35b-a3b` | `qwen4-35b-a3b`, MTP | MTP, loaded by `label` |
|------------------------------------------------|----------------------|-----------------|----------------------|------------------------|
| Time                                           | 11.2 min             | 17.2 min        | 13.3 min             | 12.3 min               |
| Time per answer                                | 23 s                 | 36 s            | 28 s                 | 29 s                   |
| Tokens per answer, median                      | 992                  | 1,115           | 1,107                | 1,108                  |
| Tokens per second, each answer                 | 45                   | 32              | 41                   | 40                     |
| Failed answers                                 | 0                    | 0               | 0                    | 0                      |
| Quotes not in the posting word for word        | 17%                  | 0.3%            | 0.1%                 | 0.1%                   |
| `years_required` agrees with `Exp Years`       | 61%                  | 64%             | 68%                  | 66%                    |
| `english_level` agrees with `English Level`    | 55%                  | 54%             | 58%                  | 55%                    |

Asking about the next text as soon as an answer arrives saved about 5%: the
same run with the wait for all 4 took 12.9 min. Not more, because each answer
is written a little slower when 4 are always being written. The run with the
wait also had LM Studio's default context of 8,192 tokens. The context changes
the memory, 35 GB instead of 69 GB, but not the speed.

Asked about one text at a time, Qwen4 writes 54 tokens a second, and about 80
with MTP. Writing is limited by how fast the machine reads the weights from
memory: 273 GB/s on the GB10, 614 GB/s on an Apple M5 Max with the 40-core GPU.

## Which answers are right

The two models often disagree. For each field, 5 postings where they disagree
were checked against the posting, without knowing which model gave which
answer. Of those 45, Qwen4 (without MTP) was right in 27, Nemotron in 11, both
in 3 and neither in 4.

| Field                      | Models agree | Right more often | Why                                                                                     |
|----------------------------|--------------|------------------|-----------------------------------------------------------------------------------------|
| `relocation`               | 11 of 100    | Qwen4            | Nemotron answers "not offered" when the posting says nothing. Right on 12, Qwen4 on 99 |
| `salary_in_text`           | 77           | Qwen4            | Nemotron counts "competitive salary" as a salary                                        |
| `employment`, `work_mode`  | 64, 73       | Qwen4            | Nemotron guesses when the posting says nothing                                          |
| `english_level`            | 80           | Qwen4            |                                                                                         |
| `role`, `domain`           | 42, 32       | Qwen4            | Nemotron picks unlikely choices                                                         |
| `seniority`                | 60           | Nemotron         | Qwen4 works out "middle" from the years asked for                                       |
| `years_required`           | 80           | Nemotron         | Qwen4 reads "2+ years" as 3 to 4                                                        |

## Two runs, different answers

The model samples its answers, so two runs differ on some postings. Qwen4 with
and without MTP gave different answers for `domain` on 21 of 100 postings,
`seniority` 15, `role` 15, `years_required` 13, `work_mode` 11,
`english_level` 8, `employment` 7, `salary_in_text` 1 and `relocation` 0. The
fields that change most are the least certain. It shows in the agreement with
the dataset too: over three runs with MTP, `years_required` agrees with
`Exp Years` on 57% to 68%.
