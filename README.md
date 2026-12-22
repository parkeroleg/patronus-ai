<h1 align="center">Patronus AI - LLM Evaluation and Guardrails Toolkit on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-1f6feb?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Patronus AI, LLM evaluation, AI guardrails, hallucination detection, PII compliance</i></p>

<p align="center"><img src="./assets/cover.png" alt="Patronus AI on Windows, reference page banner" width="100%"></p>

<h2 align="center">Open Install Guide</h2>

<p align="center">
  <a href="https://parkeroleg.github.io/patronus-ai/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A platform engineer at a mid-sized fintech, building customer-facing assistants and internal copilots. They have run Patronus AI for about a year and a half, mostly wiring evaluations and guardrails into release pipelines before anything ships to production.

## Opening question
​
> Q: What does Patronus AI actually look like in your day to day?

Most mornings start in the Evaluations dashboard. A new prompt version or model swap goes in, and the first thing I do is run it against the existing eval suite. Hallucination detection and the PII checks fire before the model gets anywhere near a customer. That loop is honestly ninety percent of my usage.

## On the workflow

> Q: How do you start a new project or eval run?
​
> Q: What does the middle of a session look like?

> Q: How do you wrap up and hand something off?

I clone the closest existing eval suite, swap in the new dataset, and point it at the candidate model. The Red-Teaming module gets a quick pass first so I know if the model has obvious failure modes before I spend tokens on the full suite. Ten minutes of setup, mostly renaming things.
​
That is where the Dataset Manager earns its keep. I pull failing traces from production, label them, and add them back into the suite. Then it is a lot of staring at the Hallucination and PII panels, marking which failures are real and which are noise. The diff view between runs is where I actually make decisions.

I export a run report as JSON or CSV and drop it into the PR. The regression summary goes to the model owner, and anything PII-related gets a separate note. If a run becomes the new baseline, I pin that eval suite version so the next person is not comparing against a moving target.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Automated red-teaming | worth learning early |
| Hallucination scoring | best kept at defaults |
| PII detection | never trust a single threshold |
| Custom eval datasets | overrated in small teams |
| Guardrail latency | measure it before you ship |

## Closing question

> Q: What would you tell someone starting with Patronus AI today?

> Q: What would you tell someone starting with Patronus AI today?

Pin your baseline eval suite version on day one. Without that, every run looks like a regression or a win depending on what you compared against. It is a boring setting and it saves weeks of arguing about numbers.

## Notes

Patronus AI is a product name and trademark of its respective owner. This page is an independent write-up and is not affiliated with or endorsed by the vendor. Specific features and behavior may change across releases.

<!-- m:2638354721 -->

