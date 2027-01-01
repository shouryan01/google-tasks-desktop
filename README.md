# Google Tasks Desktop

[![Publish](https://github.com/shouryan01/google-tasks-desktop/actions/workflows/main.yml/badge.svg?branch=main)](https://github.com/shouryan01/google-tasks-desktop/actions/workflows/main.yml)

GitHub Actions publishes installers and release notes when a new app version is pushed to `main`. macOS installers use ad hoc signing and lack Apple notarization.

## Demo Screenshot
<img width="1512" alt="Screen Shot 2023-05-31 at 9 58 13 PM" src="https://github.com/shouryan01/Google-Tasks-Desktop/assets/32345320/bee79572-7080-4730-aaa0-fb9874b98fba">

I am a heavy user of Google Tasks. I love the easy integration between all the Google services such as Gmail, Calendar and Keep. The mobile app is also excellent. However, Google forces you to use Google Tasks in this terrible interface:

<img width="1624" alt="Screen Shot 2023-06-03 at 6 50 56 PM" src="https://github.com/shouryan01/Google-Tasks-Desktop/assets/32345320/74de30d7-fb29-46cc-bb9b-7116d5cd9eaa">

## Resource Use

The screenshots below show an M1 Mac comparison of the Google Tasks sidebar in Gmail running in Chrome and Google Tasks Desktop. The desktop measurements are the baseline for the reported ratios.

| Resource | Google Tasks in Gmail (Chrome) | Google Tasks Desktop |
| --- | ---: | ---: |
| CPU usage | About 6× | 1× |
| Memory usage | About 10× | 1× |

These measurements are from the original screenshot comparison. They predate the switch to the full Google Tasks board in the desktop app.

### CPU Comparison

<img width="1072" alt="Screen Shot 2023-06-03 at 6 46 34 PM" src="https://github.com/shouryan01/Google-Tasks-Desktop/assets/32345320/1267c166-6cec-42a0-a3aa-9f1356a20b6a">

<img width="1072" alt="Screen Shot 2023-06-03 at 6 46 28 PM" src="https://github.com/shouryan01/Google-Tasks-Desktop/assets/32345320/1a054471-0624-49da-aabb-d3109c3362c8">

### RAM Comparison

<img width="1072" alt="Screen Shot 2023-06-03 at 6 45 45 PM" src="https://github.com/shouryan01/Google-Tasks-Desktop/assets/32345320/94de9ad1-a0f2-43d0-a0f8-91629ea32d59">

<img width="1072" alt="Screen Shot 2023-06-03 at 6 45 55 PM" src="https://github.com/shouryan01/Google-Tasks-Desktop/assets/32345320/c21736ae-c410-46c7-92c5-c99f5c531c3d">

That's it! The app is a no-nonsense wrapper around Google Tasks, it just works! This implementation meets all my needs and I am satisfied with it. 
If you find it useful and would want more features, please raise a PR! Issues work too, but I'll be resolving those more slowly.
