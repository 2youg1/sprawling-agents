// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import type { JSX } from "@solidjs/web";
import { Show } from "solid-js";
import type { RunId } from "../../wire";
import Unanswered from "../parts/unanswered.solid";
import { useRounds } from "../shared/rounds";
import Produced from "../talk/produced.solid";

export interface CityProducedProps {
  readonly run: RunId;
  readonly link: (totals: JSX.Element) => JSX.Element;
}

export default function CityProduced(props: CityProducedProps) {
  const { rounds, blocked } = useRounds(() => props.run);
  return (
    <>
      {props.link(<Produced rounds={rounds()} />)}
      <Show when={blocked()}>{(failure) => <Unanswered {...failure()} />}</Show>
    </>
  );
}
