import { useState } from "react";

export function useCompressionForm() {
  const [level, setLevel] = useState(6);
  const [compression, setCompression] = useState("deflate");
  const [profile, setProfile] = useState("balanced");
  const [memory, setMemory] = useState(window.innerWidth <= 760 ? 128 : 512);
  const [threads, setThreads] = useState(1);
  const [dictionary, setDictionary] = useState(0);
  const [solid, setSolid] = useState(0);
  const [adaptive, setAdaptive] = useState(false);
  return {
    level,
    setLevel,
    compression,
    setCompression,
    profile,
    setProfile,
    memory,
    setMemory,
    threads,
    setThreads,
    dictionary,
    setDictionary,
    solid,
    setSolid,
    adaptive,
    setAdaptive,
    reset(format: string) {
      setProfile("balanced");
      setLevel(format === "TAR.LZ4" ? 1 : 6);
      setCompression("deflate");
    },
  };
}
