import { AudioFrameProvider } from "./hooks/AudioFrameContext";
import { PlayerApp } from "./windows/player/PlayerApp";

function App() {
  return (
    <AudioFrameProvider>
      <PlayerApp />
    </AudioFrameProvider>
  );
}

export default App;