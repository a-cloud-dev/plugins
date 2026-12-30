# People in your photos

Photos can find the people in your pictures and put the pictures of one person together. It is switched off until you switch it on under "People", and only you can do that for your pictures.

## What happens then

- The server looks for faces in your JPEG pictures of up to 24 MB. It takes a few seconds for each one, in the background.
- For each face it keeps the place in the picture and 128 numbers that describe it. They stay in the database of this server.
- Faces that are alike become a group. You can give it a name, join two groups, hide one, or take a picture out. A picture you took out is not put there again, and later pictures follow your correction.
- Only you see groups and names. Whoever you share a picture or an album with learns nothing of them, and neither do assistants or the search of the whole cloud. If somebody else has the same picture and has faces switched on, they have their own groups and names.

## Switching off

All faces, groups, names and your consent are deleted at once. Your pictures stay as they are. If you only delete a picture or take back its folder in Files, its faces disappear from the app at once and are deleted after 30 days, in case the picture comes back. The days do not count while your account is switched off. The same happens when your account is deleted. A backup your administrator made earlier still holds them until it is deleted.

An administrator can forbid it for the whole cloud. Then it is gone from the app at once, and in the following night the data of everybody is deleted. No administrator can switch it on for you.

## It can be wrong

- It can put two people together or make two groups of one person. Then it helps to take pictures out or to join.
- Small children are the hardest. The app does not group them by itself but asks you.
- How well it works differs with age, light, glasses and origin.
- If you join pictures in which a person looks completely different, later ones may start a group of their own.

## Where the models come from

| Model | What for | Licence |
| --- | --- | --- |
| YuNet, from OpenCV | finds faces | MIT |
| SFace, from OpenCV, made smaller | tells faces apart | Apache-2.0 |

Both were trained on pictures of faces that were collected for research. The people in those pictures were, as far as we know, not asked for this use. What tells the app that a face may be a child's was learnt from FairFace by Kimmo Kärkkäinen and Jungseock Joo, CC BY 4.0. Your own pictures are never used for training.

## For administrators

Under the settings of the app you can forbid faces, and say that many pictures are gone through only at night, with the hours. New single pictures are then still looked at during the day.
