import { useEffect } from "react";

/** A local vector backdrop. Artwork and copy live on separate compositing layers. */
export function Atmosphere() {
  useEffect(() => {
    let target: HTMLElement | null = null;
    let x = 0,
      y = 0,
      tick = 0;
    const root = document.documentElement;
    const still = matchMedia("(prefers-reduced-motion: reduce)");
    const setVisibility = () => {
      root.dataset.paused = String(document.hidden || !document.hasFocus());
    };
    const move = (e: PointerEvent) => {
      if (
        still.matches ||
        root.dataset.motion === "off" ||
        root.dataset.material === "solid" ||
        e.pointerType === "touch"
      )
        return;
      const next = (e.target as Element)?.closest<HTMLElement>(
        ".cards article,.shortcut,.combo-card,.primary,.quick button,.glass-sample",
      );
      if (!next) return;
      target = next;
      x = e.clientX;
      y = e.clientY;
      if (!tick)
        tick = requestAnimationFrame(() => {
          tick = 0;
          if (!target?.isConnected) return;
          const r = target.getBoundingClientRect();
          target.style.setProperty("--lx", Math.round(x - r.left) + "px");
          target.style.setProperty("--ly", Math.round(y - r.top) + "px");
        });
    };
    document.addEventListener("pointermove", move, { passive: true });
    document.addEventListener("visibilitychange", setVisibility);
    window.addEventListener("focus", setVisibility);
    window.addEventListener("blur", setVisibility);
    setVisibility();
    return () => {
      document.removeEventListener("pointermove", move);
      document.removeEventListener("visibilitychange", setVisibility);
      window.removeEventListener("focus", setVisibility);
      window.removeEventListener("blur", setVisibility);
      cancelAnimationFrame(tick);
    };
  }, []);
  return (
    <div className="atmosphere" aria-hidden="true">
      <div className="tide" />
      <svg
        className="fluid-art"
        viewBox="0 0 1500 980"
        preserveAspectRatio="xMidYMid slice"
        xmlns="http://www.w3.org/2000/svg"
      >
        <defs>
          <linearGradient id="veil" x1="0" x2="1" y1="0" y2="0.5">
            <stop stopColor="var(--iris)" stopOpacity=".06" />
            <stop offset=".46" stopColor="var(--water)" stopOpacity=".21" />
            <stop offset=".59" stopColor="var(--water)" stopOpacity=".68" />
            <stop offset=".72" stopColor="var(--iris)" stopOpacity=".83" />
            <stop offset=".89" stopColor="var(--orchid)" stopOpacity=".62" />
            <stop offset="1" stopColor="var(--shell)" stopOpacity=".87" />
          </linearGradient>
          <linearGradient id="prism" x1="0" x2="0.8" y1=".2" y2="1">
            <stop stopColor="var(--water)" stopOpacity=".13" />
            <stop offset=".38" stopColor="var(--iris)" stopOpacity=".64" />
            <stop offset=".57" stopColor="var(--orchid)" stopOpacity=".44" />
            <stop offset=".75" stopColor="var(--shell)" stopOpacity=".60" />
            <stop offset=".95" stopColor="var(--water)" stopOpacity=".13" />
          </linearGradient>
          <linearGradient id="shimmer" x1="0" x2=".88" y1=".15" y2=".7">
            <stop stopColor="white" stopOpacity=".12" />
            <stop offset=".4" stopColor="white" stopOpacity=".75" />
            <stop offset=".54" stopColor="var(--shell)" stopOpacity=".29" />
            <stop offset=".83" stopColor="white" stopOpacity=".84" />
            <stop offset="1" stopColor="white" stopOpacity="0" />
          </linearGradient>
          <filter
            id="soft"
            x="-50%"
            y="-50%"
            width="200%"
            height="200%"
            colorInterpolationFilters="sRGB"
          >
            <feGaussianBlur stdDeviation="23" />
          </filter>
          <filter
            id="mist"
            x="-50%"
            y="-50%"
            width="200%"
            height="200%"
            colorInterpolationFilters="sRGB"
          >
            <feGaussianBlur stdDeviation="60" />
          </filter>
          <filter id="haze" x="-50%" y="-50%" width="200%" height="200%">
            <feGaussianBlur stdDeviation="5" />
          </filter>
        </defs>
        <g opacity=".85" filter="url(#mist)">
          <ellipse
            cx="45"
            cy="126"
            rx="245"
            ry="272"
            fill="var(--iris)"
            opacity=".65"
          />
          <ellipse
            cx="450"
            cy="-68"
            rx="323"
            ry="151"
            fill="var(--water)"
            opacity=".5"
          />
          <ellipse
            cx="1197"
            cy="74"
            rx="340"
            ry="155"
            fill="var(--orchid)"
            opacity=".65"
          />
          <ellipse
            cx="1486"
            cy="680"
            rx="270"
            ry="370"
            fill="var(--water)"
            opacity=".66"
          />
          <ellipse
            cx="313"
            cy="885"
            rx="242"
            ry="207"
            fill="var(--shell)"
            opacity=".68"
          />
        </g>
        <g className="glass-wave">
          <path
            d="M310-118C920-142 752 103 1092 140S1432-21 1795 128L1709-163Z"
            fill="url(#veil)"
            filter="url(#soft)"
          />
          <path
            d="M642-101C957-25 883 290 1345 165S1755 277 1530 515C1745 172 1479 117 1251 149C833 208 1089-45 642-101Z"
            fill="url(#veil)"
            opacity=".85"
          />
          <path
            d="M710-72C962-11 840 313 1360 163S1600 455 1486 553"
            stroke="url(#shimmer)"
            strokeWidth="6"
            fill="none"
            filter="url(#haze)"
          />
          <path
            d="M642-101C957-25 883 290 1345 165S1755 277 1530 515"
            stroke="url(#shimmer)"
            strokeWidth="2.4"
            fill="none"
          />
          <path
            d="M726-88C1169-17 858 279 1335 175C1570 123 1642 312 1427 564"
            stroke="url(#prism)"
            strokeWidth="27"
            fill="none"
            filter="url(#soft)"
          />
          <path
            d="M879-94C1160 16 975 174 1300 143S1610-6 1751 224"
            stroke="url(#shimmer)"
            strokeWidth="1.7"
            fill="none"
          />
          <path
            d="M1067 280C1167 87 1278 87 1436 30S1612-53 1620-73C1598 219 1236 25 1067 280Z"
            fill="url(#shimmer)"
            opacity=".67"
          />
          <path
            d="M-157 321C429 259 69 672 431 811S861 644 1237 716S1459 962 1621 1023L-202 1134Z"
            fill="url(#prism)"
            filter="url(#mist)"
            opacity=".84"
          />
          <path
            d="M-52 360C325 421 49 780 437 908S885 665 1218 823C903 745 817 1036 429 983S342 484-52 360Z"
            fill="url(#veil)"
            opacity=".77"
          />
          <path
            d="M-52 360C325 421 49 780 437 908S885 665 1218 823"
            stroke="url(#shimmer)"
            strokeWidth="4"
            fill="none"
          />
          <path
            d="M-52 360C325 421 49 780 437 908S885 665 1218 823"
            stroke="url(#shimmer)"
            strokeWidth="22"
            filter="url(#haze)"
            fill="none"
          />
          <path
            d="M-99 513C246 474 34 873 397 998S1043 624 1250 851"
            stroke="url(#prism)"
            strokeWidth="63"
            fill="none"
            filter="url(#soft)"
          />
          <path
            d="M887 1112C987 671 1283 957 1570 447L1670 1245Z"
            fill="url(#veil)"
            filter="url(#soft)"
          />
          <path
            d="M987 1077C1060 782 1482 850 1573 463C1489 950 1147 736 987 1077Z"
            fill="url(#shimmer)"
          />
        </g>
      </svg>
    </div>
  );
}
