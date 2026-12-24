# How Riemann ranks a pick

In the [Ryze replay](README.md#aram-mayhem), **Jeweled Gauntlet** shows **+96% power** and **−2.5 percentage points (pp)**. The numbers make sense together once you ask what each one compares.

- [Mechanical power](#mechanical-power) asks how much more damage you can deal before dying. It measures the gain against the champion alone.
- [Mayhem win-rate points](#mayhem) put every choice on the same 50% baseline, using match results and the mechanics of your build.
- [Arena top-4 points](#arena) measure the effect on a top-four finish. On an offer, zero marks the average eligible card in your current state.

The [Windows client](client/crates/sources/src/backend.rs) sends your match state to the backend, which scores the choices. The overlay turns the returned rankings into badges and hover details.

These are estimates from observed picks and modeled fights. Players choose what to buy and when. For example, a costly item can have a high win rate simply because players who are already ahead finish it more often.

## Mayhem

### From a score to a badge

The default ranking combines a historical association $A$ (`association_mean_logit`) and a live adjustment $M$ (`mechanistic_delta_logit`). Riemann adds them on the **log-odds** scale and ranks eligible augments from highest to lowest when the offer has match data. The sigmoid $\sigma$ converts log-odds back to a probability.

```math
\operatorname{logit}(p)=\ln\frac{p}{1-p},
\qquad \sigma(x)=\frac{1}{1+e^{-x}}
```

For a pick with match data and a visible adjustment, the [card](client/crates/core/src/analysis/offer.rs) and [item row](client/crates/core/src/analysis/rows.rs) use the combined score $S$ (`composite_score`).

```math
S=A+M,\qquad \Delta_{\mathrm{pp}}=100\bigl(\sigma(S)-0.5\bigr)
```

A score of **+3 pp** means 53% on this standardized scale. The 50% baseline stays fixed even when your champion's actual win rate is different.

### A Ryze offer, line by line

Take **Overflow** in the [README replay](README.md#aram-mayhem). Its historical score on Ryze is $A\approx0.16345$. With Rod of Ages and Archangel's Staff, the live adjustment is $M\approx0.07977$. The overlay rounds the result to **+6.1 pp**.

```math
\begin{aligned}
S &\approx 0.16345+0.07977=0.24322 \\
100\bigl(\sigma(S)-0.5\bigr)&\approx 6.051\ \text{pp}
\end{aligned}
```

How can a helpful interaction still leave a card below zero? In a separate [recorded offer](client/crates/core/tests/fixtures/api/augments.json), Ryze owns Rod of Ages and the card is **Big Brain**.

1. **Start with the match history.** Across 12,198 effective games, Big Brain trails its comparison group by 0.044832 log-odds.
2. **Add the synergy.** Rod of Ages contributes +0.014279.
3. **Remove the usual benefit.** Typical builds already account for 0.042672 in the historical score. Subtract it to avoid counting it twice.

```math
\begin{aligned}
M &\approx 0.014279-0.042672 \\
  &= -0.028393 \\
S &\approx -0.044832-0.028393 \\
  &= -0.073225 \\
\Delta_{\mathrm{pp}} &\approx -1.83\ \text{pp}
\end{aligned}
```

The positive synergy falls short of the benefit in typical builds. That brings the card to **−1.8 pp**. Its separate `power_score` of 0.19383 rounds to **+19%**.

Why does Big Brain come first in the recording? That response uses `scoring_mode = "power"`. The [current client](client/crates/core/src/api/requests.rs) leaves the mode at the backend default, `winrate`. You can still inspect power on hover.

### Where the historical estimate comes from

Riemann compares picks on the same champion. For augments it uses the same rarity when enough results are available, then falls back to the broader champion pool. It prefers evidence for the relevant slot when available. Older compatible patches count less, and results from before a relevant rework get zero weight. With $n_j$ games from a patch $j$ steps back, the effective sample size is

```math
N_{\mathrm{eff}}=\sum_{j\ \mathrm{compatible}} 0.70^j n_j.
```

**Augments.** Suppose $\delta$ is the unknown log-odds difference between a pick and its comparison group. The model combines the win and game counts with a prior centered at $m$, normally the fitted effect in typical builds. The narrow part of the prior favors small departures from $m$. The wider part allows an unusual pick to stand out.

```math
\delta\sim 0.9\,\mathcal{N}(m,0.10^2)+0.1\,\mathcal{N}(m,0.50^2)
```

With counts for both groups, the model conditions on their total wins to remove the shared baseline. It combines the resulting approximate likelihood $L_j$ for each compatible patch with the prior $\pi$.

```math
p(\delta\mid\text{games})\propto\pi(\delta)\prod_j L_j(\delta)^{0.70^j}
```

The posterior mean of $\delta$ gives $A$. The 5th and 95th percentiles give the 90% interval. With few games, the prior carries more weight. When the entire offer lacks usable games, the win-rate ranking falls back to the champion's available standings.

**Items.** The model first estimates how the item performs on other champions in the same role. The champion's own games move that estimate toward the raw log-odds difference $r$. A slot-specific estimate repeats this step using the champion's all-slot estimate as its starting point $m$.

```math
A=m+w(r-m),\qquad w=\frac{s^2}{s^2 F(q)+v}
```

Here $s$ measures how much effects typically vary and $v$ is sampling variance. For the all-slot estimate, a low pick rate $q$ increases the selection factor $F(q)$ and reduces the weight placed on the item's own results.

```math
F(q)=\max\left(1,\left[\frac{\phi(\Phi^{-1}(q))}{q}\right]^2\right)
```

Here $\phi$ and $\Phi$ are the standard normal density and cumulative distribution. The model clips $q$ just inside $(0,1)$ before evaluating the formula. The slot-specific step uses $F=1$. With no usable observations, the estimate stays at $m$.

### What changes in this match

Let $B$ be your build, $c$ a candidate and $h(B)$ the modeled features of the build, including attacks, abilities, durability and sustain. The model applies stat conversions and caps before comparing the build with and without $c$.

```math
\Delta h_c(B)=h(B\cup\{c\})-h(B)
```

Riemann learns weights $\theta$ for each role from historical win counts using logistic regression. It compares the live gain with a reference gain $\overline{\Delta h}_c$ and adds the remaining rules $R_c$.

```math
M=\theta^\top\bigl(\Delta h_c(B)-\overline{\Delta h}_c\bigr)+R_c
```

For an augment, the reference averages its gain across the champion's core builds, weighted by games. For an item, it averages the loss from removing it from core builds that contain it. With no suitable build, the reference uses the champion alone.

The subtraction prevents the model from crediting the same typical benefit twice. Additional rules cover effects such as wasted crit chance, item timing and ally or enemy matchups. When a positive pair bonus overlaps a computed interaction, only the excess is added. An empirical trio can add a bonus when you complete it, after accounting for positive pair synergy.

**Shop and opening routes.** Inventory rules can take precedence over score. For example, Weapon of Destiny can dictate the first Legendary. To plan the core build, Riemann simulates buying the leading item, updates the inventory and scores the remaining choices again. The [opening picker](client/crates/core/src/view/panel.rs) shows the sum of the successive composite scores along each route. A route labeled **+0.31** uses log-odds units.

### Armor, magic resistance and health

The [defense panel](client/crates/core/src/analysis/defense.rs) asks where the next gold buys the most effective health. Riemann computes the fraction of incoming damage that gets through each resistance after each enemy's penetration, then takes a weighted average $f$. With health $H$, effective health is $E=H/f$. If one point of stat $x$ costs $c_x$ gold, its relative gain per gold is

```math
V_x=\frac{1}{c_x}\frac{\partial\ln E}{\partial x}.
```

The panel divides each value by the value of health. In the [Ezreal example](README.md#how-much-is-armor-worth-on-ezreal), $V_{\mathrm{armor}}/V_{\mathrm{health}}\approx1.38$. The next gold buys 38% more protection as armor, even after penetration.

### Mechanical power

For a modeled Mayhem fight, power is $P(B)=D(B)E(B)$. Here $D$ is damage per second and $E$ is effective health including sustain over ten seconds. The [power breakdown](client/crates/core/src/why/power.rs) expresses the marginal gain as a share of the champion's power **before any items or augments**.

```math
\text{Power gain}=100\,\frac{P(B\cup\{c\})-P(B)}{P(\varnothing)}\%
```

This denominator explains how a gain can exceed 100%. If the champion alone scores 100 units and a pick takes the current build from 300 to 420, the gain is **120%** on this scale.

For up to four interacting partners, the model uses Shapley values. It averages each partner's contribution to the pick's gain across all orders in which the partners could join the build. The enemy team can count as one partner. For larger sets it measures each pair separately and groups the remaining interactions together.

### Reading the hover details

**Why the numbers can differ.** When the adjustment rounds to 0.0 pp, the stats line uses `standardized_wr_delta`. For augments this averages the sigmoid over the posterior before subtracting 0.5.

The [item ledger](client/crates/core/src/why/item.rs) and individual [synergy lines](client/crates/core/src/why/mod.rs) use the slope at the 50% baseline, $\sigma'(0)=1/4$. This makes the terms additive before rounding.

```math
100\bigl(\sigma(x)-0.5\bigr)\approx25x
```

For example, a 0.04 shift adds 1.0 pp to the ledger. In the [Jinx replay](README.md#which-item-should-jinx-buy-next), Infinity Edge has $A\approx0.02257$ and $M\approx0.23028$. Here is what the two calculations give before the last rounding step.

```math
\begin{aligned}
\text{Ledger} &= 25(A+M) \approx 6.32\ \text{pp}\\
\text{Badge} &= 100\bigl(\sigma(A+M)-0.5\bigr) \approx 6.29\ \text{pp}
\end{aligned}
```

Both round to **+6.3 pp**. The ledger rounds each part independently, so its two lines show **+0.6** and **+5.8**. The [augment list](client/crates/core/src/why/augment.rs) also omits the standalone and reference terms.

**Top percentage.** This is the champion-wide standing before live adjustments. Rank 24 of 104 gives $\lceil100\cdot24/104\rceil=24$, or **Top 24%**. The best of the offered cards can still be far from the champion's best overall.

**Popular trap.** Big Brain also carries this warning. Riemann counts an augment as popular if it ranks in the top two tiers or has a pick rate of at least 5%. The warning requires at least 500 effective games, a historical estimate of −0.5 pp or worse and a 90% interval entirely below zero. The warning adds no penalty to the score.

**Close call.** The [90% interval](client/crates/core/src/analysis/evidence.rs) describes historical evidence. To test sensitivity to selection bias, the backend shifts the log-odds interval $[L,U]$ by $M$ and widens it by a bias allowance $b$ on each side.

```math
I=[L+M-b,\ U+M+b]
```

For two sampled augments ranked by win rate, the leader is clear if its lower bound beats the runner-up's upper bound. With overlapping ranges, the overlay flags a close call unless the lead exceeds both bias allowances combined **and** the estimated probability of beating the runner-up is at least 90%. This probability compares the picks.

## Arena

The target is finishing **in the top four**. The [Skarner example](README.md#arena) shows why the highest historical rate can lose to a better matchup. Riemann first estimates how the pick changes the next fights, then uses Arena results to express that change in top-4 points.

### Damage and survival

When at least two opposing teams remain, a known next opponent gets 65% of the weight. The other teams share the remaining 35% by team size. Riemann applies penetration to each enemy separately. For example, against 100 armor, 30% armor penetration and 10 lethality leave 60 effective armor, so 62.5% of physical damage gets through.

```math
\begin{aligned}
a&=\max(0,100(1-0.30)-10)=60 \\
\frac{100}{100+a}&=0.625
\end{aligned}
```

The model combines the fractions of physical, magic and true damage that get through, weighted by opponent. Dividing health by that combined fraction gives effective health. If a pick changes effective health by a fraction $h$ and damage output by a fraction $d$, its starting score is

```math
s=100\bigl(\lambda h+(1-\lambda)d+u\bigr).
```

The survival weight $\lambda$ is 0.60 for a primary tank and 0.45 otherwise. The utility term $u$ covers effects such as a revive or ally protection. For example, 10% more effective health and 5% more damage give a tank $100(0.6\cdot0.10+0.4\cdot0.05)=8$ power points before utility.

### From power to top-4 points

For new augments, the historical comparison group is the champion's listed picks of the same rarity. Prismatic items and boots each have their own group. Let $p$ be the observed top-4 rate and $s_0$ the power score in a neutral fight. Bars denote averages weighted by games within the group.

```math
r=100(p-\bar p)-k(s_0-\bar s_0)
```

Riemann estimates the slope $k$ by comparing the same pick across champions. It converts power points to top-4 points. The residual $r$ captures what neutral power did not explain. With $n$ games and a fitted prior weight of $g$ games, the calibrated score is

```math
T=k\,s_{\mathrm{live}}+\frac{n}{n+g}\,r.
```

More games give the residual more influence. A pick without a matching observation uses calibrated power alone. An upgrade also uses just the model, since the historical rate describes taking the augment for the first time. Legendary items can use purchase and build-path counts to adjust their power score. Their observed top-4 rate is shown for context because players who survive longer can buy more items.

### Offers and rerolls

The backend orders calibrated cards by $T$. When it can score the eligible pool $\mathcal{C}$ for that offer, it subtracts the same **unweighted** pool mean from each card for display. This preserves the ranking.

```math
\text{Offer pp}_i=T_i-\frac{1}{|\mathcal{C}|}\sum_{j\in\mathcal{C}}T_j
```

For [Skarner's Goliath](README.md#arena), $T=2.9002$. Subtracting the pool mean of about 0.469 leaves **+2.431 pp**, shown as **+2.4 pp**. Shop recommendations skip this offer adjustment.

You can check the same calculation in the [recorded Arena offer](client/crates/core/tests/fixtures/api/arena_augment.json). Gamba Anvil has a 64.7% historical top-4 rate over 864 games. Its calibrated score of 1.0956 minus the pool mean of about 0.3825 gives **+0.713 pp**, shown as **+0.7 pp**.

The [Arena view](client/crates/core/src/view/arena.rs) shows the historical rate separately. Its approximate 95% interval describes the observed difference from the peer average, using a half-width of $196\sqrt{p(1-p)/n}$ pp. Gamba Anvil's observed difference is +0.215 pp with a half-width of about 3.19 pp. On Arena cards, a popular trap needs at least 1,000 games and an observed difference of −2 pp or worse.

Every card has a reroll of its own. With three scored augments $T_1\geq T_2\geq T_3$, rerolling the best one leaves a fresh card beside the second best. Take the remaining eligible scores from lowest to highest, $v_1\leq\cdots\leq v_N$, excluding the visible cards. Riemann suggests that reroll when $T_1$ is below

```math
\mathbb{E}[\max(v,T_2)]=\frac{1}{N}\sum_{i=1}^{N}\max(v_i,T_2).
```

The other two cards can be rerolled before the best one is picked, at no risk. For $N\geq2$ that adds

```math
\sum_{i=2}^{N}\max(v_i,T_1)\,\frac{i-1}{\binom{N}{2}}-T_1
```

on average. Each pair of fresh cards is equally likely in this model, and card $i$ is the higher of a pair with each of the $i-1$ cards below it. The overlay mentions it from 1 pp on.

Without Arena calibration, the overlay labels the score as power and the backend uses a fixed reroll threshold of 2 power points.
