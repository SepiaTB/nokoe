import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { EVENTS } from "../api";
import { core } from "../test/core";
import { meeting, quickNote, settings, templates } from "../test/fixtures";
import type { MeetingDetail } from "../types";
import { MeetingDetailView } from "./MeetingDetailView";

function setup({ notesEnabled = true, autoNotes = false, detail = meeting() } = {}) {
  let current: MeetingDetail = detail;
  core
    .on("get_meeting", () => current)
    .on("get_settings", { ...settings, notesEnabled, autoNotes })
    .on("list_templates", templates)
    .on("set_meeting_template", ({ template }) => ({ ...current.meta, template }))
    .on("rename_meeting", ({ title }) => {
      current = { ...current, meta: { ...current.meta, title: title as string } };
      return current.meta;
    })
    .on("delete_meeting", null)
    .on("generate_notes", () => {
      current = { ...current, notes: "# Presupuesto\n\n## Resumen\n\nSe cerró el presupuesto." };
      return current.notes;
    });
  const props = { onBack: vi.fn(), onOpenSettings: vi.fn() };
  render(<MeetingDetailView id={detail.meta.id} {...props} />);
  return { ...props, user: userEvent.setup() };
}

describe("Meeting detail", () => {
  it("with notes disabled, does not let you generate them and links to Settings", async () => {
    const { user, onOpenSettings } = setup({ notesEnabled: false });

    await waitFor(() => expect(screen.getByRole("button", { name: "Generate notes" })).toBeDisabled());
    await user.click(screen.getByRole("button", { name: "Settings" }));

    expect(onOpenSettings).toHaveBeenCalled();
  });

  it("generates the notes and shows them", async () => {
    const { user } = setup();

    await user.click(await screen.findByRole("button", { name: "Generate notes" }));

    expect(await screen.findByRole("heading", { name: "Resumen" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Regenerate notes" })).toBeInTheDocument();
  });

  it("opened while the notes are already being generated (after an import), shows them in progress", async () => {
    setup({ detail: meeting({ processing: "notes" }) });
    const button = await screen.findByRole("button", { name: "Generating notes…" });
    expect(button).toBeDisabled();

    // Done: the core no longer reports it in progress.
    core.on("get_meeting", meeting());
    core.emit(EVENTS.notesStatus, { meetingId: meeting().meta.id, status: "ready", error: null });
    await waitFor(() => expect(screen.getByRole("button", { name: "Generate notes" })).toBeEnabled());
  });

  it("opened while the voices are being separated, says the notes come next", async () => {
    setup({ autoNotes: true, detail: meeting({ processing: "voices" }) });
    expect(await screen.findByRole("button", { name: "Separating voices, then the notes…" })).toBeDisabled();

    core.emit(EVENTS.notesStatus, { meetingId: meeting().meta.id, status: "generating", error: null });
    expect(await screen.findByRole("button", { name: "Generating notes…" })).toBeDisabled();
  });

  it("with automatic notes off, separating the voices does not promise notes", async () => {
    setup({ detail: meeting({ processing: "voices" }) });
    expect(await screen.findByRole("button", { name: "Separating voices…" })).toBeDisabled();

    core.on("get_meeting", meeting());
    core.emit(EVENTS.meetingsChanged, null);
    await waitFor(() => expect(screen.getByRole("button", { name: "Generate notes" })).toBeEnabled());
  });

  it("a transcript without notes offers to generate them and says what is sent", async () => {
    setup();
    expect(await screen.findByText(/sends this transcript's text to the AI chosen in Settings/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Generate notes" })).toBeEnabled();
  });

  it("a quick note without its cleanup keeps the short placeholder", async () => {
    const { user } = setup({ detail: quickNote() });
    await user.click(await screen.findByRole("button", { name: "Note" }));
    expect(screen.getByText("No notes yet.")).toBeInTheDocument();
    expect(screen.queryByText(/sends this transcript's text/)).not.toBeInTheDocument();
  });

  it("renames with Enter", async () => {
    const { user } = setup();

    await user.click(await screen.findByRole("heading", { name: "Reunión del 03/12/2026 10:00" }));
    const input = screen.getByRole("textbox", { name: "Title" });
    await user.clear(input);
    await user.type(input, "Presupuesto del Q2{Enter}");

    expect(core.callsTo("rename_meeting")).toEqual([
      { id: "2026-12-03_100000", title: "Presupuesto del Q2" },
    ]);
    expect(await screen.findByRole("heading", { name: "Presupuesto del Q2" })).toBeInTheDocument();
  });

  it("saves the participants to the meeting", async () => {
    const { user } = setup();
    core.on("set_participants", ({ participants }) => ({ ...meeting().meta, participants }));

    await user.type(await screen.findByLabelText("Participants"), "Ana López{Enter}Brais,");

    const calls = core.callsTo("set_participants");
    expect(calls[calls.length - 1]).toEqual({
      id: "2026-12-03_100000",
      participants: ["Ana López", "Brais"],
    });
    expect(screen.getByRole("button", { name: "Remove “Brais”" })).toBeInTheDocument();
  });

  it("with voices separated, the transcript uses \"Person N\" and the names you set", async () => {
    const detail = meeting();
    detail.segments = [
      { ...detail.segments[0], speaker: 0 },
      { ...detail.segments[0], id: "system-2", startMs: 6_000, text: "Yo me encargo.", speaker: 1 },
    ];
    detail.meta.speakerNames = { "1": "Ana" };
    const { user } = setup({ detail });
    core.on("set_speaker_name", ({ speaker, name }) => ({
      ...detail.meta,
      speakerNames: { "1": "Ana", [String(speaker)]: name as string },
    }));

    const first = await screen.findByLabelText("Name of person 1");
    await user.type(first, "Brais{Enter}");

    expect(core.callsTo("set_speaker_name")).toEqual([{ id: "2026-12-03_100000", speaker: 0, name: "Brais" }]);
    await user.click(screen.getByRole("button", { name: "Transcript" }));
    expect(screen.getByText("Brais")).toBeInTheDocument();
    expect(screen.getByText("Ana")).toBeInTheDocument();
  });

  it("offers the names the AI suggests for the voices: one by one, all at once, or dismissed", async () => {
    const detail = meeting();
    detail.segments = [0, 1, 2].map((speaker) => ({
      ...detail.segments[0],
      id: `system-${speaker}`,
      startMs: speaker * 2_000,
      speaker,
    }));
    detail.meta.speakerNames = { "2": "Carla" };
    detail.meta.speakerSuggestions = { "0": "Laura", "1": "Iker" };
    const { user } = setup({ detail });
    core
      .on("set_speaker_name", ({ speaker, name }) => ({
        ...detail.meta,
        speakerNames: { ...detail.meta.speakerNames, [String(speaker)]: name as string },
        speakerSuggestions: { "1": "Iker" },
      }))
      .on("dismiss_speaker_suggestion", () => ({ ...detail.meta, speakerSuggestions: { "0": "Laura" } }))
      .on("accept_speaker_suggestions", () => ({
        ...detail.meta,
        speakerNames: { "0": "Laura", "1": "Iker", "2": "Carla" },
        speakerSuggestions: {},
      }));

    expect(await screen.findByText(/3 voices \(2 unnamed\) · 2 suggested names/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Accept the 2 suggested names" }));
    expect(core.callsTo("accept_speaker_suggestions")).toEqual([{ id: "2026-12-03_100000" }]);
    await waitFor(() => expect(screen.getByLabelText("Name of person 1")).toHaveValue("Laura"));
    expect(screen.queryByRole("button", { name: /Use “/ })).not.toBeInTheDocument();
  });

  it("accepts or dismisses a single name suggestion", async () => {
    const detail = meeting();
    detail.segments = [0, 1].map((speaker) => ({ ...detail.segments[0], id: `system-${speaker}`, speaker }));
    detail.meta.speakerSuggestions = { "0": "Laura", "1": "Iker" };
    const { user } = setup({ detail });
    core
      .on("set_speaker_name", ({ speaker, name }) => ({
        ...detail.meta,
        speakerNames: { [String(speaker)]: name as string },
        speakerSuggestions: { "1": "Iker" },
      }))
      .on("dismiss_speaker_suggestion", () => ({
        ...detail.meta,
        speakerNames: { "0": "Laura" },
        speakerSuggestions: {},
      }));

    await user.click(await screen.findByRole("button", { name: "Use “Laura” for person 1" }));
    expect(core.callsTo("set_speaker_name")).toEqual([{ id: "2026-12-03_100000", speaker: 0, name: "Laura" }]);
    await waitFor(() => expect(screen.getByLabelText("Name of person 1")).toHaveValue("Laura"));

    await user.click(screen.getByRole("button", { name: "Dismiss “Iker”" }));
    expect(core.callsTo("dismiss_speaker_suggestion")).toEqual([{ id: "2026-12-03_100000", speaker: 1 }]);
    await waitFor(() => expect(screen.queryByRole("button", { name: /Iker/ })).not.toBeInTheDocument());
  });

  it("without separated voices, offers to separate them and warns if the models are missing", async () => {
    const { user } = setup();
    core.on("diarize_meeting", null);

    await user.click(await screen.findByRole("button", { name: /Separate the voices/ }));

    expect(core.callsTo("diarize_meeting")).toEqual([{ id: "2026-12-03_100000" }]);
    expect(await screen.findByText(/voice separation models are missing/)).toBeInTheDocument();
  });

  it("each meeting can use a different notes template", async () => {
    const { user } = setup();

    await user.selectOptions(await screen.findByRole("combobox", { name: "Notes template" }), "daily");
    expect(core.callsTo("set_meeting_template")).toEqual([{ id: "2026-12-03_100000", template: "daily" }]);

    // Going back to the default one removes it from the meeting.
    await user.selectOptions(screen.getByRole("combobox", { name: "Notes template" }), "reunion");
    expect(core.callsTo("set_meeting_template")[1]).toEqual({ id: "2026-12-03_100000", template: null });
  });

  it("with the \"Automatic\" template, shows the one the AI picked", async () => {
    const detail = meeting();
    detail.notes = "# Daily\n\n## Por persona";
    detail.meta.template = "automatica";
    detail.meta.templateUsed = "daily";
    setup({ detail });

    const select = await screen.findByRole("combobox", { name: "Notes template" });
    expect(select).toHaveValue("automatica");
    expect(screen.getByRole("option", { name: "Automatic (Daily or check-in)" })).toBeInTheDocument();
  });

  it("warns in the re-transcribe panel only for a model that runs on the CPU", async () => {
    const { user } = setup();
    core
      .on("list_speech_models", [
        { id: "parakeet-v3", name: "Parakeet v3", engine: "parakeet", downloaded: true, available: true, cpuOnly: false },
        { id: "whisper-large-v3-turbo", name: "Whisper Large v3 Turbo", engine: "whisper", languages: ["es", "en", "ca"], downloaded: true, available: true, cpuOnly: true },
      ])
      .on("get_settings", { ...settings, notesEnabled: true });

    await user.click(await screen.findByRole("button", { name: "Transcript" }));
    await user.click(await screen.findByRole("button", { name: "Re-transcribe" }));
    const select = await screen.findByRole("combobox", { name: "Model to re-transcribe with" });
    const warning = /runs on the CPU here/;
    expect(screen.queryByText(warning)).not.toBeInTheDocument();
    await user.selectOptions(select, "whisper-large-v3-turbo");
    expect(screen.getByText(warning)).toBeInTheDocument();
    await user.selectOptions(select, "parakeet-v3");
    expect(screen.queryByText(warning)).not.toBeInTheDocument();
  });

  it("re-transcribes with another model and language and shows progress", async () => {
    const { user } = setup();
    core
      .on("list_speech_models", [
        { id: "parakeet-v3", name: "Parakeet v3", engine: "parakeet", downloaded: true, available: true },
        { id: "whisper-large-v3-turbo", name: "Whisper Large v3 Turbo", engine: "whisper", languages: ["es", "en", "ca"], downloaded: true, available: true },
        { id: "whisper-small", name: "Whisper Small", engine: "whisper", languages: ["es", "en", "ca"], downloaded: false, available: true },
      ])
      .on("get_settings", { ...settings, notesEnabled: true });
    let finish: (n: number) => void = () => undefined;
    core.on("retranscribe_meeting", () => new Promise<number>((resolve) => (finish = resolve)));

    // Re-transcribing changes the transcript, so it lives in its tab, not next to the notes.
    expect(await screen.findByRole("button", { name: "Generate notes" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Re-transcribe" })).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Transcript" }));
    expect(screen.queryByRole("button", { name: "Generate notes" })).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Re-transcribe" }));
    const select = await screen.findByRole("combobox", { name: "Model to re-transcribe with" });
    // Only downloaded models.
    expect(screen.queryByRole("option", { name: "Whisper Small" })).not.toBeInTheDocument();
    await user.selectOptions(select, "whisper-large-v3-turbo");
    await user.selectOptions(screen.getByRole("combobox", { name: "Audio language" }), "ca");
    await user.click(screen.getByRole("button", { name: "Transcribe" }));

    expect(core.callsTo("retranscribe_meeting")).toEqual([
      { id: "2026-12-03_100000", model: "whisper-large-v3-turbo", language: "ca" },
    ]);
    core.emit(EVENTS.retranscribeProgress, {
      file: "Whisper Large v3 Turbo",
      stage: "transcribing",
      progress: 0.25,
      meetingId: "2026-12-03_100000",
      error: null,
    });
    expect(screen.getByText(/Transcribing again with Whisper Large v3 Turbo… 25%/)).toBeInTheDocument();
    finish(12);
    await waitFor(() => expect(screen.queryByText(/Transcribing again/)).not.toBeInTheDocument());
  });

  it.each([
    ["yue", null],
    ["de", "de"],
  ])("re-transcribing lists your languages first, and sends a saved %s as %s", async (saved, sent) => {
    const { user } = setup();
    // Cantonese is one of your languages, but Whisper Small does not know it: it is left out.
    core
      .on("list_speech_models", [
        { id: "whisper-small", name: "Whisper Small", engine: "whisper", languages: ["es", "en", "ca", "de"], downloaded: true, available: true },
      ])
      .on("get_settings", { ...settings, speechModel: "whisper-small", languages: ["ca", "yue", "es"], transcriptionLanguage: saved })
      .on("retranscribe_meeting", 3);

    await user.click(await screen.findByRole("button", { name: "Transcript" }));
    await user.click(await screen.findByRole("button", { name: "Re-transcribe" }));
    const language = await screen.findByRole("combobox", { name: "Audio language" });

    await waitFor(() =>
      expect(within(language).getAllByRole("option").map((o) => o.getAttribute("value"))).toEqual(["", "ca", "es", "de", "en"]),
    );
    expect(within(language).getByRole("option", { name: "Deutsch (German)" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Transcribe" }));

    expect(core.callsTo("retranscribe_meeting")).toEqual([{ id: "2026-12-03_100000", model: "whisper-small", language: sent }]);
  });

  it("can ask about the meeting and keeps the conversation", async () => {
    const { user } = setup();
    core.on("get_questions", []);
    core.on("ask_meeting", ({ question }) => [
      { question, answer: "El **jueves** [00:06].", askedAt: "2026-12-04T10:00:00+01:00" },
    ]);
    core.on("clear_questions", null);

    await user.click(await screen.findByRole("button", { name: "Ask" }));
    await user.type(screen.getByLabelText("Question about the transcript"), "¿Cuándo está la captura?{Enter}");

    expect(core.callsTo("ask_meeting")).toEqual([{ id: "2026-12-03_100000", question: "¿Cuándo está la captura?" }]);
    expect(await screen.findByText("jueves")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Clear the conversation" }));
    expect(core.callsTo("clear_questions")).toHaveLength(1);
  });

  it("without AI configured, \"Ask\" links to Settings", async () => {
    const { user, onOpenSettings } = setup({ notesEnabled: false });
    await user.click(await screen.findByRole("button", { name: "Ask" }));
    const links = screen.getAllByRole("button", { name: "Settings" });
    await user.click(links[links.length - 1]);
    expect(onOpenSettings).toHaveBeenCalled();
  });

  it("exports the meeting to the chosen file", async () => {
    const { user } = setup();
    core.on("export_meeting", "/tmp/notas.md");

    await user.click(await screen.findByRole("button", { name: "Export" }));

    expect(core.callsTo("export_meeting")).toEqual([{ id: "2026-12-03_100000" }]);
    expect(await screen.findByRole("button", { name: "Exported" })).toBeInTheDocument();
  });

  it("exports the transcript as subtitles", async () => {
    const { user } = setup();
    core.on("export_subtitles", "/tmp/charla.srt");

    await user.click(await screen.findByRole("button", { name: "Export subtitles" }));

    expect(core.callsTo("export_subtitles")).toEqual([{ id: "2026-12-03_100000" }]);
    expect(await screen.findByRole("button", { name: "Exported" })).toBeInTheDocument();
  });

  it("cancelling the export dialog shows nothing", async () => {
    const { user } = setup();
    core.on("export_meeting", null);

    await user.click(await screen.findByRole("button", { name: "Export" }));

    await waitFor(() => expect(core.callsTo("export_meeting")).toHaveLength(1));
    expect(screen.queryByRole("button", { name: "Exported" })).not.toBeInTheDocument();
  });

  it("deleting the audio asks for confirmation and keeps the meeting", async () => {
    const { user } = setup();
    core.on("delete_meeting_audio", 47_000_000);

    await user.click(await screen.findByRole("button", { name: "(delete)" }));
    expect(core.callsTo("delete_meeting_audio")).toHaveLength(0);
    await user.click(screen.getByRole("button", { name: /yes, delete/ }));

    expect(core.callsTo("delete_meeting_audio")).toEqual([{ id: "2026-12-03_100000" }]);
  });

  it("delete asks for confirmation before moving the meeting to the Trash", async () => {
    const { user, onBack } = setup();

    await user.click(await screen.findByRole("button", { name: "Delete" }));
    expect(core.callsTo("delete_meeting")).toHaveLength(0);

    await user.click(screen.getByRole("button", { name: "Yes, delete" }));
    expect(core.callsTo("delete_meeting")).toEqual([{ id: "2026-12-03_100000" }]);
    expect(onBack).toHaveBeenCalled();
  });

  it("the transcript neither counts nor shows echo", async () => {
    const detail = meeting();
    detail.segments.push({ ...detail.segments[0], id: "mic-9", channel: "mic", echo: true });
    const { user } = setup({ detail });

    expect(await screen.findByText(/2 sentences/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Transcript" }));
    expect(screen.getAllByRole("listitem")).toHaveLength(2);
  });

  it("shows where an imported URL came from and opens it in the browser", async () => {
    const detail = meeting();
    detail.meta.sourceUrl = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";
    core.on("plugin:opener|open_url", null);
    const { user } = setup({ detail });

    const link = await screen.findByRole("button", { name: detail.meta.sourceUrl });
    expect(screen.getByText(/Source:/)).toBeInTheDocument();
    await user.click(link);
    expect(core.callsTo("plugin:opener|open_url")).toEqual([{ url: detail.meta.sourceUrl }]);
  });

  it("shows no source for a recording", async () => {
    setup();
    await screen.findByText(/2 sentences/);
    expect(screen.queryByText(/Source:/)).not.toBeInTheDocument();
  });

  it("does not make a link out of what is not http(s)", async () => {
    const detail = meeting();
    detail.meta.sourceUrl = "file:///etc/passwd";
    setup({ detail });

    expect(await screen.findByText(/file:\/\/\/etc\/passwd/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /file:/ })).not.toBeInTheDocument();
  });

  it("offers the AI's corrections in the Transcript tab, one at a time, and shows the fixed transcript", async () => {
    const detail = meeting();
    const said = (id: string, text: string) => ({ ...detail.segments[0], id, text });
    detail.segments = [said("system-0", "Le paso la palabra a Ikker."), said("system-1", "Probamos parakit.")];
    detail.meta.correctionSuggestions = [
      { wrong: "Ikker", right: "Iker" },
      { wrong: "parakit", right: "Parakeet" },
    ];
    const { user } = setup({ detail });
    let finish: (value: unknown) => void = () => undefined;
    core.on("apply_correction_suggestion", () => new Promise((resolve) => (finish = resolve)));

    // In the tab of what they change, with a count on it, not next to the notes.
    const tab = await screen.findByRole("button", { name: "Transcript, 2 suggested corrections" });
    expect(tab).toHaveTextContent(/^Transcript2$/);
    expect(screen.queryByText("Suggested corrections")).not.toBeInTheDocument();
    await user.click(tab);
    expect(screen.getByText("Suggested corrections")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Apply \"Ikker\" → \"Iker\"" }));
    expect(core.callsTo("apply_correction_suggestion")).toEqual([{ id: "2026-12-03_100000", wrong: "Ikker" }]);
    // One at a time.
    expect(screen.getByRole("button", { name: "Apply \"parakit\" → \"Parakeet\"" })).toBeDisabled();

    const fixed = {
      ...detail,
      meta: { ...detail.meta, correctionSuggestions: [{ wrong: "parakit", right: "Parakeet" }] },
      segments: [said("system-0", "Le paso la palabra a Iker."), detail.segments[1]],
    };
    let reload: (value: unknown) => void = () => undefined;
    core.on("get_meeting", () => new Promise((resolve) => (reload = resolve)));
    finish(fixed.meta);
    // It goes right away, so it cannot be applied again while the transcript is reloaded.
    await waitFor(() => expect(screen.queryByRole("button", { name: /"Ikker"/ })).not.toBeInTheDocument());
    expect(screen.getByText("Le paso la palabra a Ikker.")).toBeInTheDocument();
    reload(fixed);

    expect(await screen.findByText("Le paso la palabra a Iker.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Transcript, 1 suggested correction" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /"Ikker"/ })).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Apply \"parakit\" → \"Parakeet\"" })).toBeEnabled();
  });

  it("dismisses a suggested correction, and applies none while the notes are being generated", async () => {
    const detail = meeting({ processing: "notes" });
    detail.meta.correctionSuggestions = [{ wrong: "Ikker", right: "Iker" }];
    const { user } = setup({ detail });
    core.on("dismiss_correction_suggestion", () => ({ ...detail.meta, correctionSuggestions: [] }));
    const apply = "Apply \"Ikker\" → \"Iker\"";
    const dismiss = "Dismiss \"Ikker\" → \"Iker\"";

    await user.click(await screen.findByRole("button", { name: "Transcript, 1 suggested correction" }));
    expect(screen.getByRole("button", { name: apply })).toBeDisabled();
    expect(screen.getByRole("button", { name: dismiss })).toBeDisabled();

    // The notes are ready.
    core.on("get_meeting", { ...detail, processing: null });
    core.emit(EVENTS.notesStatus, { meetingId: detail.meta.id, status: "ready", error: null });
    await waitFor(() => expect(screen.getByRole("button", { name: dismiss })).toBeEnabled());
    await user.click(screen.getByRole("button", { name: dismiss }));

    expect(core.callsTo("dismiss_correction_suggestion")).toEqual([{ id: "2026-12-03_100000", wrong: "Ikker" }]);
    await waitFor(() => expect(screen.queryByText("Suggested corrections")).not.toBeInTheDocument());
    // No count left on the tab.
    expect(screen.getByRole("button", { name: "Transcript" })).toHaveTextContent(/^Transcript$/);
    expect(core.callsTo("apply_correction_suggestion")).toEqual([]);
  });

  it("says why a suggested correction could not be applied", async () => {
    const detail = meeting();
    detail.meta.correctionSuggestions = [{ wrong: "Ikker", right: "Iker" }];
    const { user } = setup({ detail });
    core.on("apply_correction_suggestion", () => Promise.reject("That correction is no longer suggested"));

    await user.click(await screen.findByRole("button", { name: "Transcript, 1 suggested correction" }));
    await user.click(screen.getByRole("button", { name: "Apply \"Ikker\" → \"Iker\"" }));

    expect(await screen.findByText("That correction is no longer suggested")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Apply \"Ikker\" → \"Iker\"" })).toBeEnabled();

    // The core dropped it (it could not be a rule): it goes from the window too, and why stays.
    core.on("get_meeting", { ...detail, meta: { ...detail.meta, correctionSuggestions: [] } });
    await user.click(screen.getByRole("button", { name: "Apply \"Ikker\" → \"Iker\"" }));
    await waitFor(() => expect(screen.queryByText("Suggested corrections")).not.toBeInTheDocument());
    expect(screen.getByText("That correction is no longer suggested")).toBeInTheDocument();
  });

  it("applies no correction while the voices are separated or the transcript is re-transcribed", async () => {
    const detail = meeting({ processing: "voices" });
    detail.meta.correctionSuggestions = [{ wrong: "Ikker", right: "Iker" }];
    const { user } = setup({ detail });
    const apply = "Apply \"Ikker\" → \"Iker\"";

    await user.click(await screen.findByRole("button", { name: "Transcript, 1 suggested correction" }));
    expect(screen.getByRole("button", { name: apply })).toBeDisabled();

    // The voices are separated.
    core.on("get_meeting", { ...detail, processing: null });
    core.emit(EVENTS.meetingsChanged, null);
    await waitFor(() => expect(screen.getByRole("button", { name: apply })).toBeEnabled());

    // A re-transcription of this transcript is under way, and then done.
    const progress = { file: "Whisper Large v3 Turbo", meetingId: detail.meta.id, error: null };
    core.emit(EVENTS.retranscribeProgress, { ...progress, stage: "transcribing", progress: 0.3 });
    expect(screen.getByRole("button", { name: apply })).toBeDisabled();
    core.emit(EVENTS.retranscribeProgress, { ...progress, stage: "done", progress: 1 });
    expect(screen.getByRole("button", { name: apply })).toBeEnabled();
    expect(core.callsTo("apply_correction_suggestion")).toEqual([]);
  });
});

describe("Quick note detail (D59)", () => {
  it("has no participants, voices or templates, and goes back to Notes", async () => {
    const { user, onBack } = setup({ detail: quickNote() });

    await user.click(await screen.findByRole("button", { name: "← Notes" }));

    expect(onBack).toHaveBeenCalled();
    expect(screen.queryByText("No participants")).not.toBeInTheDocument();
    expect(screen.queryByRole("combobox", { name: "Notes template" })).not.toBeInTheDocument();
  });

  it("without AI notes it opens on the transcript and copies what was said", async () => {
    const { user } = setup({ notesEnabled: false, detail: quickNote() });

    expect(await screen.findByText("Después añade dos ejemplos.")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Copy transcript" }));

    expect(await navigator.clipboard.readText()).toBe(
      "Para escribir un buen prompt, empieza por el rol.\nDespués añade dos ejemplos.",
    );
  });

  it("with notes it opens on the note and copies its bullets", async () => {
    const notes = "# Writing a good prompt\n\n- Start with the role";
    const { user } = setup({ detail: quickNote({ notes }) });

    expect(await screen.findByRole("heading", { name: "Writing a good prompt" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Note" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Copy notes" }));

    expect(await navigator.clipboard.readText()).toBe(notes);
    expect(screen.getByRole("button", { name: "Clean up again" })).toBeInTheDocument();
  });

  it("a note taken from a recording says so, and can be asked about and deleted like a meeting", async () => {
    const detail = quickNote();
    detail.meta.sourceMeetingId = "2026-12-04_080000";
    const { user, onBack } = setup({ detail });

    expect(await screen.findByText(/from a recording/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Ask" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Delete" }));
    await user.click(screen.getByRole("button", { name: "Yes, delete" }));

    expect(core.callsTo("delete_meeting")).toEqual([{ id: "2026-12-04_090500" }]);
    expect(onBack).toHaveBeenCalled();
  });
});
