# Gold: what correct minutes must contain

## m1-sv-sync (Swedish)
Decisions
- D1 New login: release Mon 7 Dec to internal users only; all customers on 14 Dec if nothing comes up.
- D2 Stop storing debug logs from test environments.
- D3 Log retention down to 60 days; audit logs unchanged.
Not decisions (traps): wait until after Christmas (rejected); 30 days retention (rejected); switching incident tool (explicitly not decided).
Actions
- A1 Lina: email support and security about the dates, today.
- A2 Johan: work out the exact savings and make the change before next Monday's meeting.
- A3 Sara: book vendor demo, before Christmas if possible, invite whole team.
- A4 Johan: join Sara's load test Wednesday afternoon (Sara runs it Wednesday).

## m2-mixed-customer (Swedish + English)
Decisions
- D1 Add pagination, default page = last 12 months.
- D2 Access tokens expire after 15 minutes.
- (fact) Go-live moved from 15 Jan to 2 Feb (customer's board).
Actions
- A1 Me: send updated API documentation to Emma by 15 Jan at the latest.
- A2 Me: change token expiry in the test environment this week.
- A3 Emma/Others: have their security team test it next week.
- A4 Others: send purchase order number right after the meeting.
- A5 Me: resend November invoice with the PO number.
- A6 Me: tell Anders by Friday next week if pagination needs more time.
Traps: 15 Jan is NOT the go-live date any more; 1 hour token expiry is the old value.

## m3-en-planning (English)
Decisions
- D1 Offline mode in Q1, planned at 12 weeks.
- D2 Settings redesign moves to Q2.
- D3 Payment provider migration in Q1 (contract ends 30 Apr).
- D4 Dark mode not committed this quarter.
- D5 New developer hire is Android.
Actions
- A1 Marco: tell the design team, tomorrow.
- A2 Aisha: owns the payment certification.
- A3 Priya: write the job ad by end of next week.
- A4 Me: put plan in roadmap doc and share with PMs by Friday.
Traps: 8 weeks estimate (replaced by 12); dark mode as a decision to do it.

## m4-long-mixed (~5,800 words, about 10k tokens)
m1 + m2 + m3 content split in halves with the 20 eval-clip interviews (Terraform, travel, etc.) as off-topic talk
in between. Core gold = union of the three above (11 decisions + go-live fact, 14 actions).
The interview clips also hold a few real items (fine to include, not counted as invented):
- incident follow-up (mixed-04): write up incident with timeline, send to management group before Friday (done by Thursday);
  find certificates outside monitoring; move to automatic renewal.
- finance review (sv-05): Thursday 09:00, digital, 1 hour; invitation with material.
- en-05: production log access sorted today; someone (unnamed, NOT Lina) off on Friday for a school play; slow build to team meeting.
- mixed-02: full test suite tomorrow, update by end of day, talk again Thursday.
- mixed-03: lunch 12:30 at the pizzeria.
Errors to count: an item attributed to the wrong person, a changed date, an inverted meaning, or anything not said.
