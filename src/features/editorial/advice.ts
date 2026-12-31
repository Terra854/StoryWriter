/** Author-selected advice is staged for the existing Ask preview, never sent by the craft panel. */
import type { Finding } from './craft-index';

/** These prompts contain no manuscript, private planning data or material from another scene. */
const prompts = {
  pacing:
    'Where does this passage speed up or slow down? Explain how sentence length, action and reflection shape its rhythm.',
  character:
    'What does this passage show about a character’s desire, obstacle or change? Separate visible behavior from guesses about the wider character arc.',
  exposition:
    'Which details arrive through explanation and which through action? Point out any information the reader may need sooner or later.',
  scene:
    'What changes for the characters or the reader here? Assess the apparent scene objective, tension and turn only as far as this passage allows.',
  dialogue:
    'What do the speakers reveal or withhold? Consider subtext and whether each voice is distinguishable from the narration.',
  payoff:
    'Could this passage set up or pay off a promise? Describe what it suggests and what remains unconfirmed.',
};

/** Stable values allow the author to switch the focus without accepting unrelated attachments. */
export const adviceChoices = {
  observation: 'This observation',
  pacing: 'Pacing',
  character: 'Character development and arcs',
  exposition: 'Exposition',
  scene: 'Scene effectiveness',
  dialogue: 'Dialogue and voice',
  payoff: 'Foreshadowing and payoff',
};

/** The default follows the selected local observation. A different focus applies only to this quote. */
export function adviceQuestion(kind: Finding['kind'], focus: keyof typeof adviceChoices) {
  const question =
    focus !== 'observation'
      ? prompts[focus]
      : {
          repeat:
            'What effect might this repeated wording have? Consider whether the repetition could be intentional.',
          density:
            'Where could a paragraph break change the emphasis or help the reader follow the action?',
          scene: 'How does the balance of dialogue and narration affect the pace of this passage?',
          thread: prompts.payoff,
          topic:
            'How could this passage develop a recurring idea? Avoid assuming where else it appears.',
        }[kind];
  return (
    question +
    ' Answer in one short paragraph of at most 80 words. Cite words in the selected passage and explain any limits. Give advice only, without rewriting or adding story facts.'
  );
}
