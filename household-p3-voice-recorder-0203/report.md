# Household check: org.plentysoftware.recorder.debug

## Problems

- Nothing happened after tapping **Settings > Your data > Move to a new phone > Save to a folder**
- Nothing happened after tapping **Settings > Your data > Move to a new phone > Send to a phone nearby**
- CRASH after tapping **Settings > Your data > Move to a new phone > Choose what to export**
```
25:45.641  4717  4717 E AndroidRuntime: 	at com.android.org.conscrypt.OpenSSLCipher.engineDoFinal(OpenSSLCipher.java:374)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at javax.crypto.Cipher.doFinal(Cipher.java:2056)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.connect.ConnectBox$Companion.sealWith(ConnectBox.kt:72)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyLan.send(PlentyLan.kt:77)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyTransferActivity.sendNearby(PlentyTransferActivity.kt:195)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyTransferActivity.page$lambda$3$0(PlentyTransferActivity.kt:110)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyTransferActivity.$r8$lambda$f-AdrI-YRdv8MI18RgjiEOWVIUg(Unknown Source:0)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyTransferActivity$$ExternalSyntheticLambda8.invoke(D8$$SyntheticClass:0)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyTransferActivity.withEverything$lambda$0$1$1(PlentyTransferActivity.kt:156)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyTransferActivity.$r8$lambda$UwZg0D0nHMsl5Z6jKDabQviRImw(Unknown Source:0)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyTransferActivity$$ExternalSyntheticLambda40.invoke(D8$$SyntheticClass:0)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyEverything.tellSkipped(PlentyEverything.kt:300)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyTransferActivity.withEverything$lambda$0$1(PlentyTransferActivity.kt:156)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyTransferActivity.$r8$lambda$9WSZh0Gx8pKWXbMIH27OqhU7cRk(Unknown Source:0)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at org.plentysoftware.share.PlentyTransferActivity$$ExternalSyntheticLambda2.run(D8$$SyntheticClass:0)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at android.os.Handler.handleCallback(Handler.java:958)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at android.os.Handler.dispatchMessage(Handler.java:99)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at android.os.Looper.loopOnce(Looper.java:205)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at android.os.Looper.loop(Looper.java:294)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at android.app.ActivityThread.main(ActivityThread.java:8177)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at java.lang.reflect.Method.invoke(Native Method)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at com.android.internal.os.RuntimeInit$MethodAndArgsCaller.run(RuntimeInit.java:552)
12-08 22:25:45.641  4717  4717 E AndroidRuntime: 	at com.android.internal.os.ZygoteInit.main(ZygoteInit.java:971)

```
Screen: normal, 1080x2400, text 1x (set up by the workflow)


## Plenty Connect app first


![Plenty Connect app: joined](shots/001-plenty-connect-app-joined.png)  
Plenty Connect app: joined

- the Plenty Connect app joined the test household


## light


![light: first open 1](shots/002-light-first-open-1.png)  
light: first open 1

![light: first open 2](shots/003-light-first-open-2.png)  
light: first open 2

![light: first open 3](shots/004-light-first-open-3.png)  
light: first open 3

![light: main screen](shots/005-light-main-screen.png)  
light: main screen

![light: main screen: Play From your old phone (recording)](shots/006-light-main-screen-play-from-your-old-phone-recording.png)  
light: main screen: Play From your old phone (recording)

- light: main screen: opened Play From your old phone (recording)

![light: main screen: Play From your old phone (recording) > Star (changed)](shots/007-light-main-screen-play-from-your-old-phone-recording-star-ch.png)  
light: main screen: Play From your old phone (recording) > Star (changed)

![light: main screen: Play From your old phone (recording) > Share with someone (changed)](shots/008-light-main-screen-play-from-your-old-phone-recording-share-w.png)  
light: main screen: Play From your old phone (recording) > Share with someone (changed)

![light: main screen: Play From your old phone (recording) > More (changed)](shots/009-light-main-screen-play-from-your-old-phone-recording-more-ch.png)  
light: main screen: Play From your old phone (recording) > More (changed)

![light: main screen: Play From your other phone (recording)](shots/010-light-main-screen-play-from-your-other-phone-recording.png)  
light: main screen: Play From your other phone (recording)

- light: main screen: opened Play From your other phone (recording)

![light: main screen: Play From your other phone (recording) > Star (changed)](shots/011-light-main-screen-play-from-your-other-phone-recording-star-.png)  
light: main screen: Play From your other phone (recording) > Star (changed)

![light: main screen: Play From your other phone (recording) > Share with someone (changed)](shots/012-light-main-screen-play-from-your-other-phone-recording-share.png)  
light: main screen: Play From your other phone (recording) > Share with someone (changed)

![light: main screen: Play From your other phone (recording) > More (changed)](shots/013-light-main-screen-play-from-your-other-phone-recording-more-.png)  
light: main screen: Play From your other phone (recording) > More (changed)

![light: tab Record](shots/014-light-tab-record.png)  
light: tab Record

![light: settings](shots/015-light-settings.png)  
light: settings

![Settings > Plenty Connect](shots/016-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen

- Settings > Plenty Connect > Sync now: changed something on the page

![Settings > Plenty Connect > Sync now (changed)](shots/017-settings-plenty-connect-sync-now-changed.png)  
Settings > Plenty Connect > Sync now (changed)

![Settings > Plenty Connect > Sync in the background, Every 15 minutes](shots/018-settings-plenty-connect-sync-in-the-background-every-15-minu.png)  
Settings > Plenty Connect > Sync in the background, Every 15 minutes

- Settings > Plenty Connect > Sync in the background, Every 15 minutes: opened a dialog

![Settings > Plenty Connect > About Sync in the background](shots/019-settings-plenty-connect-about-sync-in-the-background.png)  
Settings > Plenty Connect > About Sync in the background

- Settings > Plenty Connect > About Sync in the background: opened a dialog

![Settings > Plenty Connect > About Encrypted link](shots/020-settings-plenty-connect-about-encrypted-link.png)  
Settings > Plenty Connect > About Encrypted link

- Settings > Plenty Connect > About Encrypted link: opened a dialog

- Settings > Plenty Connect > Sync now, Synced: synced (the row may already read Synced)

- Settings > Plenty Connect > Voice recordings: changed something on the page

![Settings > Plenty Connect > Voice recordings (changed)](shots/021-settings-plenty-connect-voice-recordings-changed.png)  
Settings > Plenty Connect > Voice recordings (changed)

![Settings > Other ways to sync](shots/022-settings-other-ways-to-sync.png)  
Settings > Other ways to sync

- Settings > Other ways to sync: opened a new screen

![Settings > Other ways to sync > Sync with your other phone, Off](shots/023-settings-other-ways-to-sync-sync-with-your-other-phone-off.png)  
Settings > Other ways to sync > Sync with your other phone, Off

- Settings > Other ways to sync > Sync with your other phone, Off: opened a new screen

![Settings > Other ways to sync > Sync with your other phone, Off > Pair a phone](shots/024-settings-other-ways-to-sync-sync-with-your-other-phone-off-p.png)  
Settings > Other ways to sync > Sync with your other phone, Off > Pair a phone

- Settings > Other ways to sync > Sync with your other phone, Off > Pair a phone: opened a new screen

![Settings > Other ways to sync > Sync with your other phone, Off > About Pair a phone](shots/025-settings-other-ways-to-sync-sync-with-your-other-phone-off-a.png)  
Settings > Other ways to sync > Sync with your other phone, Off > About Pair a phone

- Settings > Other ways to sync > Sync with your other phone, Off > About Pair a phone: opened a dialog

![Settings > Other ways to sync > About Sync with your other phone](shots/026-settings-other-ways-to-sync-about-sync-with-your-other-phone.png)  
Settings > Other ways to sync > About Sync with your other phone

- Settings > Other ways to sync > About Sync with your other phone: opened a dialog

![Settings > Other ways to sync > Sync through a folder, Off](shots/027-settings-other-ways-to-sync-sync-through-a-folder-off.png)  
Settings > Other ways to sync > Sync through a folder, Off

- Settings > Other ways to sync > Sync through a folder, Off: opened a new screen

- Settings > Other ways to sync > Sync through a folder, Off > Choose folder, None: opened another app (com.google.android.documentsui)

![Settings > Other ways to sync > Sync through a folder, Off > About Choose folder](shots/028-settings-other-ways-to-sync-sync-through-a-folder-off-about-.png)  
Settings > Other ways to sync > Sync through a folder, Off > About Choose folder

- Settings > Other ways to sync > Sync through a folder, Off > About Choose folder: opened a dialog

![Settings > Other ways to sync > Sync through a folder, Off > Lock the sync files, With the backup password](shots/029-settings-other-ways-to-sync-sync-through-a-folder-off-lock-t.png)  
Settings > Other ways to sync > Sync through a folder, Off > Lock the sync files, With the backup password

- Settings > Other ways to sync > Sync through a folder, Off > Lock the sync files, With the backup password: opened a dialog

![Settings > Other ways to sync > Sync through a folder, Off > About Lock the sync files](shots/030-settings-other-ways-to-sync-sync-through-a-folder-off-about-.png)  
Settings > Other ways to sync > Sync through a folder, Off > About Lock the sync files

- Settings > Other ways to sync > Sync through a folder, Off > About Lock the sync files: opened a dialog

![Settings > Other ways to sync > About Sync through a folder](shots/031-settings-other-ways-to-sync-about-sync-through-a-folder.png)  
Settings > Other ways to sync > About Sync through a folder

- Settings > Other ways to sync > About Sync through a folder: opened a dialog

![Settings > Your data](shots/032-settings-your-data.png)  
Settings > Your data

- Settings > Your data: opened a new screen

![Settings > Your data > Choose what to export](shots/033-settings-your-data-choose-what-to-export.png)  
Settings > Your data > Choose what to export

- Settings > Your data > Choose what to export: opened a dialog

![Settings > Your data > About Choose what to export](shots/034-settings-your-data-about-choose-what-to-export.png)  
Settings > Your data > About Choose what to export

- Settings > Your data > About Choose what to export: opened a dialog

- Settings > Your data > Choose what to import: opened another app (com.google.android.documentsui)

![Settings > Your data > About Choose what to import](shots/035-settings-your-data-about-choose-what-to-import.png)  
Settings > Your data > About Choose what to import

- Settings > Your data > About Choose what to import: opened a dialog

![Settings > Your data > Move to a new phone](shots/036-settings-your-data-move-to-a-new-phone.png)  
Settings > Your data > Move to a new phone

- Settings > Your data > Move to a new phone: opened a new screen

- Settings > Your data > Move to a new phone > Save to a folder: **nothing happened**

![Settings > Your data > Move to a new phone > About Save to a folder](shots/037-settings-your-data-move-to-a-new-phone-about-save-to-a-folde.png)  
Settings > Your data > Move to a new phone > About Save to a folder

- Settings > Your data > Move to a new phone > About Save to a folder: opened a dialog

![Settings > Your data > Move to a new phone > Share](shots/038-settings-your-data-move-to-a-new-phone-share.png)  
Settings > Your data > Move to a new phone > Share

- Settings > Your data > Move to a new phone > Share: opened a dialog

![Settings > Your data > Move to a new phone > About Share](shots/039-settings-your-data-move-to-a-new-phone-about-share.png)  
Settings > Your data > Move to a new phone > About Share

- Settings > Your data > Move to a new phone > About Share: opened a dialog

- Settings > Your data > Move to a new phone > Send to a phone nearby: **nothing happened**

- Settings > Your data > Move to a new phone > Choose what to export: **crashed**


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["s1:oPPgzkF09BBiDxASe3n-3uQOo1hSWAPljQ12KLLwMnTDWeV6oA", "dev_VRyO3ema.", "removed", null], ["s1:UtINZpka28x80EoY8XWi9vRZGwu7gpyTVJ1jovXdqteIhQaBXAE", "dev_ETskfERH.", "on", null], ["s1:lvb5otwakqVF3v7GiwwFv587pHOkN2nmfVIUVel20Ex8fKup8JcmuLRdivct5obU2_LfFl9h", "dev_Fquo9_R_.", "on", null]], "records": {"recordings": {"(other)": 5}}}

![reinstalled: first open 1](shots/040-reinstalled-first-open-1.png)  
reinstalled: first open 1

![reinstalled: first open 2](shots/041-reinstalled-first-open-2.png)  
reinstalled: first open 2

![reinstalled: first open 3](shots/042-reinstalled-first-open-3.png)  
reinstalled: first open 3

![reinstalled: after Use Plenty Connect](shots/043-reinstalled-after-use-plenty-connect.png)  
reinstalled: after Use Plenty Connect

- uninstalled and installed again: {"devices": [["s1:oPPgzkF09BBiDxASe3n-3uQOo1hSWAPljQ12KLLwMnTDWeV6oA", "dev_VRyO3ema.", "removed", null], ["s1:UtINZpka28x80EoY8XWi9vRZGwu7gpyTVJ1jovXdqteIhQaBXAE", "dev_ETskfERH.", "on", null], ["s1:lvb5otwakqVF3v7GiwwFv587pHOkN2nmfVIUVel20Ex8fKup8JcmuLRdivct5obU2_LfFl9h", "dev_Fquo9_R_.", "removed", "dev_QnaqOs2wCfmN"], ["s1:lvb5otwakqVF3v7GiwwFv587pHOkN2nmfVIUVel20Ex8fKup8JcmuLRdivct5obU2_LfFl9h", "dev_QnaqOs2w.", "on", null]], "records": {"recordings": {"(other)": 5}}}

![reinstalled: main screen](shots/044-reinstalled-main-screen.png)  
reinstalled: main screen

![Plenty Connect page](shots/045-plenty-connect-page.png)  
Plenty Connect page

![left Plenty Connect](shots/046-left-plenty-connect.png)  
left Plenty Connect

![join screen](shots/047-join-screen.png)  
join screen

- left and joined again: {"devices": [["s1:oPPgzkF09BBiDxASe3n-3uQOo1hSWAPljQ12KLLwMnTDWeV6oA", "dev_VRyO3ema.", "removed", null], ["s1:UtINZpka28x80EoY8XWi9vRZGwu7gpyTVJ1jovXdqteIhQaBXAE", "dev_ETskfERH.", "on", null], ["s1:lvb5otwakqVF3v7GiwwFv587pHOkN2nmfVIUVel20Ex8fKup8JcmuLRdivct5obU2_LfFl9h", "dev_Fquo9_R_.", "removed", "dev_QnaqOs2wCfmN"], ["s1:lvb5otwakqVF3v7GiwwFv587pHOkN2nmfVIUVel20Ex8fKup8JcmuLRdivct5obU2_LfFl9h", "dev_QnaqOs2w.", "on", null]], "records": {"recordings": {"(other)": 5}}}
# The test household

- Declan (admin): the app on the emulator joins as him.
- Sam: shares a calendar (Sam's footy), a note (Holiday ideas) and a list (Camping gear) with Declan, can edit;
  keeps a diary note and a text to himself (Declan must not see them).
- The household: Family calendar (with Dinner at Nan's), School terms (a calendar link, from the server),
  Groceries shopping list, a Wi-Fi note (view only), Aunty May (a family contact), a library card in Wallet.
- Declan's old phone (removed from the server): one of each thing for every app, "From your old phone (…)". They must come back.
- Declan's work phone (still on the server): one of each, "From your other phone (…)". They stay that phone's.
- Recordings (with their audio): from the old phone, a plain one, a WAV meeting with a description, transcript and markers, a FLAC
  song idea and a 41 MB WAV lecture (sent in pieces); one from the work phone; and "Sam's voice memo" shared with Declan, view only.
- Recipes: a meal on the plan with each recipe. Warranty: a warranty. Plants: a home with a plant in it. Files: Declan's settings with two clouds, from the old phone.
- Talk: a contact, a call and a text from each phone (and the same for Contacts, Phone and Messages on their own).

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: TEST-HOUS-EHLD
Plenty Connect 0.20.3 on port 8787, data in /tmp/household-qTHCPD
```
