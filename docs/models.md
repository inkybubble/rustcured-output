# Models

`label` and the recipe example ask `qwen4-35b-a3b` by default: Qwen4-35B-A3B,
a mixture of experts that uses about 3B of its weights for each token. Before
it, the default was `nvidia/nemotron-3-nano-4b`. This page compares the two on
the job-postings [example](examples.md), then the default with its MLX builds on
an Apple M5 Max.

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

## On an Apple M5 Max

The same model in MLX format, on a MacBook with an M5 Max and 128 GB, against
the last run above. All five runs read the same 100 postings, 4 at a time, with
the full context and the same questions.

LM Studio has two engines that run these builds: oMLX (Apple M5+) 0.12.0, and
Splash 1.9.3. Splash also uses a small draft model,
`RadixArk/Qwen4-35B-A3B-Dflash2`, which does the job of the MTP draft head. The
MLX builds have no MTP draft head, so oMLX writes without one.

|                                             | GB10, GGUF with MTP | oMLX, 4-bit | oMLX, 8-bit | Splash, 4-bit | Splash, 8-bit |
|---------------------------------------------|---------------------|-------------|-------------|---------------|---------------|
| Time                                        | 12.3 min            | 7.4 min     | 9.4 min     | 3.6 min       | 5.0 min       |
| Time per answer                             | 29 s                | 18 s        | 22 s        | 9 s           | 12 s          |
| Tokens per answer, median                   | 1,108               | 1,054       | 1,020       | 1,154         | 1,154         |
| Tokens per second, each answer              | 40                  | 63          | 47          | 137           | 104           |
| Failed answers                              | 0                   | 0           | 0           | 0             | 0             |
| Quotes not in the posting word for word     | 0.1%                | 2.5%        | 1.5%        | 1.7%          | 1.3%          |
| `years_required` agrees with `Exp Years`    | 66%                 | 54%         | 62%         | 65%           | 57%           |
| `english_level` agrees with `English Level` | 55%                 | 47%         | 56%         | 54%           | 59%           |
| Right, of 64 disputed answers               | 38                  | 27          | 39          | 31            | 38            |

- oMLX takes 40% less time than the GB10 with the 4-bit build, and 23% less
  with the 8-bit one. Splash takes about half as long as oMLX.
- The 8-bit build answers as well as the GB10 run. The 4-bit build seems to
  answer a little worse.
- Most of the quotes that don't match differ only in case, spaces or
  punctuation.

The disputed answers are up to 8 per field where the five runs didn't all give
the same answer. The right answer was decided from the posting alone, without
seeing what any run had answered. They are the hard cases, so the scores say
which run did better, not how often a run is right.

The example's 100 postings can differ between machines. These runs read the
GB10's. The Mac's own copy of the example has 100 other postings, which are the
ones behind the [README](../README.md)'s results. On those, the four Mac runs
took 7.1, 9.4, 3.5 and 5.0 minutes, in the order of the table.

### Loading the MLX builds

Download `qwen/qwen4-35b-a3b` in LM Studio, with its draft model, and set `MODEL`
in `crates/label/src/job.rs` to `"qwen/qwen4-35b-a3b"`. `label` then loads it by
itself. To load it ahead of time:

```
lms load qwen/qwen4-35b-a3b -c 1048576 --parallel 4
```

- LM Studio runs it on Splash, even when oMLX is the engine selected for MLX
  models. It loads the build selected in LM Studio, 4-bit or 8-bit.
- `label` can't use oMLX yet. oMLX runs the build when LM Studio's Python SDK
  loads it by its folder, `lmstudio-community/Qwen4-35B-A3B-MLX-8bit`, but then
  LM Studio's model list doesn't show it as loaded, and `label` stops. The runs
  above used a copy of `label` without that check.

## Listing the choices in the prompt

The prompt lists the choices after each question. The runs above are from before
it did. The choices were only in the schema, which limits what the model can
write, so the model couldn't know them before it answered. It showed most in
`role`: for a manual QA job, the reason said the work is testing, and the answer
was "other".

The same 100 postings on the M5 Max, without the choices in the prompt and with
them:

|                                                          | oMLX, 4-bit | with choices | Splash, 4-bit | with choices | Splash, 8-bit | with choices |
|----------------------------------------------------------|-------------|--------------|---------------|--------------|---------------|--------------|
| Right, of the disputed answers                           | 27 of 64    | 54 of 64     | 31 of 64      | 52 of 63     | 38 of 64      | 55 of 62     |
| `role` fits `Primary Keyword`, where one choice is clear | 46 of 77    | 71 of 77     | 43 of 77      | 70 of 76     | 53 of 77      | 71 of 76     |
| `years_required` agrees with `Exp Years`                 | 54%         | 73%          | 65%           | 71%          | 57%           | 70%          |
| `english_level` agrees with `English Level`              | 47%         | 50%          | 54%           | 48%          | 59%           | 50%          |
| Failed answers                                           | 0           | 0            | 0             | 1            | 0             | 1            |
| Time                                                     | 7.4 min     | 9.1 min      | 3.6 min       | 4.5 min      | 5.0 min       | 5.3 min      |

- It helps more than a larger build or another engine does.
- It takes longer, by about a quarter with the 4-bit build and 6% with the 8-bit
  one, because the model reasons more. The two failed answers were cut off at
  `MAX_TOKENS`. The next run asks about them again.
- `seniority` doesn't improve. The 4-bit build still works out a level from the
  years asked for.
- The disputed answers were picked where the runs without the choices disagreed,
  which favors the runs with them. The other rows don't have that problem.

The last run is `label` as it is now, loading the model by itself.

## Which answers are right

Nemotron and Qwen4, both on the GB10, often disagree. For each field, 5 postings
where they disagree were checked against the posting, without knowing which
model gave which answer. Of those 45, Qwen4 (without MTP) was right in 27,
Nemotron in 11, both in 3 and neither in 4.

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
