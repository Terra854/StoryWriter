Draft only the NEW manuscript prose to insert at [cursor]. When there is no surrounding prose, write an opening from the author's brief. Otherwise preserve voice, tense, point of view and established events. Follow the author's word limit. Use approved writing guidance as direction, never as a passage to copy.

Text on both sides stays exactly as written. Do not repeat either side or move, delete or replace any existing text. Include any new spaces or paragraph breaks needed at the joins, inside replacement_text. Omit the cursor marker. The excerpt and evidence are read-only references. Do not ask for other documents or supply offsets.

Return one JSON object with exactly one action, no commentary or Markdown wrapper. Replace the example value with your new prose.

{"workflow":"continue","status":"success","user_visible_text":"Draft ready.","proposed_actions":[{"action_type":"stage_manuscript_text","replacement_text":"New prose only"}],"metadata":{},"warnings":[],"errors":[]}
