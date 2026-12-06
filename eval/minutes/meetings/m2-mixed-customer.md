---
title: Avstämning med Nordbanken
date: 2026-12-02
start: "14:00"
end: "14:38"
duration: 38 min
languages: [sv, en]
app: Zoom
models: [pianissimo-sv, parakeet-tdt-0.6b-v3]
---

# Avstämning med Nordbanken

**Me:** Hej Anders, innan resten av ert team ansluter, hur ser det ut från er sida med integrationen?

**Others:** Hej. Ja, den fungerar i vår testmiljö nu, men vi har sett att svarstiderna ibland går upp mot tre sekunder när vi hämtar kontoutdrag. Det måste vi titta på innan vi går live, för kravet är under en sekund.

**Me:** Okej, det har jag inte hört förut. Vet ni om det gäller alla anrop eller bara de stora utdragen?

**Others:** Mest de stora, när det är mer än tolv månader bakåt. Men jag ser att Emma och Tom har anslutit nu, så vi kanske ska byta till engelska.

**Me:** Yes, let's switch to English. Hi Emma, hi Tom, welcome. Anders just mentioned that the response times for large statements go up to around three seconds.

**Others:** Hi. Yes, that's the main thing we wanted to talk about today. Our requirement is one second at the ninety fifth percentile. Can you fix that before go-live?

**Me:** I think so. The most likely reason is that we fetch the whole history and then filter. We could add pagination so you get twelve months at a time. Would that work for you?

**Others:** Pagination is fine for us, as long as the default page is the last twelve months. Tom, does that work with the app?

**Others:** It works, but we need the new API documentation at least two weeks before go-live, so our developers can update the client.

**Me:** That's fair. When is go-live now? I had the fifteenth of January in my notes.

**Others:** We actually moved it. The board wanted to wait until after the quarterly report, so the new date is the second of February.

**Me:** Okay, the second of February, good to know. Then we have more time. So we add pagination with a default of twelve months, and we send you the updated API documentation by the fifteenth of January at the latest. Does that sound good?

**Others:** Yes, agreed.

**Me:** Good. Who on your side should get the documentation?

**Others:** Send it to me, Emma, and I'll forward it to the developers.

**Me:** Perfect. Next thing on my list was the security review. Where are we with that?

**Others:** Our security team has one open finding. They want the access tokens to expire after fifteen minutes instead of one hour.

**Others:** Do we really need fifteen minutes? It will mean a lot more token refreshes.

**Others:** That's what the policy says. I don't think we can negotiate it.

**Me:** We can do fifteen minutes, it's a configuration change on our side. I'll make that change in the test environment this week, so your security team can verify it.

**Others:** Great, thank you. I'll tell them to test it next week.

**Me:** And the last thing, the invoice for the extra work in November. Did that reach you?

**Others:** I haven't seen it. Can you send it again? And please put the purchase order number on it, otherwise our finance department sends it back.

**Me:** Yes, of course. Could you send me the purchase order number? I don't think I have it.

**Others:** I'll send it to you right after the meeting.

**Me:** Thanks. Then I'll resend the invoice once I have it. Anything else from your side?

**Others:** No, I think that's all. Thanks everyone.

**Me:** Thank you, talk soon. Anders, stanna kvar en minut om du har tid.

**Others:** Ja, visst.

**Me:** Jag ville bara säga att vi kanske behöver lite mer tid för pagineringen än jag sa. Om det blir problem så hör jag av mig senast på fredag nästa vecka.

**Others:** Det är lugnt. Hör av dig bara.
