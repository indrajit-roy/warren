import { observer } from "mobx-react-lite";
import type { ReactNode } from "react";
import { useEffect, useState } from "react";
import {
  Platform,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  useColorScheme,
  useWindowDimensions,
  View,
} from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, withSpring } from "react-native-reanimated";
import { themeStore } from "@control-plane/core/theme-store";
import type { Colors } from "@control-plane/core/tokens";
import { darkColors, lightColors } from "@control-plane/core/tokens";
import type { VpnProfile } from "@control-plane/core/vpn-store";
import { vpnStore } from "@control-plane/core/vpn-store";

// The stores are the same ones that the Vite page uses. They talk to the Tauri core.
void themeStore.start();
void vpnStore.start();

const statusLabels: Record<VpnProfile["status"]["kind"], string> = {
  off: "Off",
  connecting: "Connecting…",
  connected: "Connected",
  failed: "Failed",
};

/** Gives the colours for the theme of the window. The Tauri core sets that theme. */
function useColors(): Colors {
  return useColorScheme() === "dark" ? darkColors : lightColors;
}

/** Gives the colour of a status. One colour has one meaning in the whole app. */
function statusColor(kind: VpnProfile["status"]["kind"], colors: Colors): string {
  const byKind = {
    off: colors.ink3,
    connecting: colors.warn,
    connected: colors.up,
    failed: colors.down,
  };
  return byKind[kind];
}

/** Opens the file selector of the web view and gives the chosen .ovpn file to the store. */
function chooseProfileFile(): void {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = ".ovpn";
  input.onchange = () => {
    const file = input.files?.[0];
    if (file) void vpnStore.importProfile(file);
  };
  input.click();
}

/**
 * A button with a fill, or a quiet text button.
 *
 * @example
 * <Button label="Add profile" look="accent" onPress={open} />
 */
function Button({
  label,
  look = "fill",
  disabled = false,
  onPress,
}: {
  label: string;
  look?: "fill" | "onInset" | "accent" | "danger" | "text" | "textAccent" | "textDanger";
  disabled?: boolean;
  onPress: () => void;
}) {
  const colors = useColors();
  const isText = look.startsWith("text");
  const background = {
    fill: colors.fill,
    onInset: colors.surface,
    accent: colors.accent,
    danger: colors.down,
    text: undefined,
    textAccent: undefined,
    textDanger: undefined,
  }[look];
  const textColor = {
    fill: colors.ink,
    onInset: colors.ink,
    accent: colors.onStrong,
    danger: colors.onStrong,
    text: colors.ink2,
    textAccent: colors.accent,
    textDanger: colors.down,
  }[look];
  return (
    <Pressable
      accessibilityRole="button"
      disabled={disabled}
      onPress={onPress}
      style={[
        !isText && styles.button,
        { backgroundColor: background, opacity: disabled ? 0.6 : 1 },
      ]}
    >
      <Text style={[isText ? styles.small : styles.buttonLabel, { color: textColor }]}>
        {label}
      </Text>
    </Pressable>
  );
}

const trackWidth = 42;
const trackPadding = 3;
const knobSize = 18;
const knobRoom = trackWidth - trackPadding * 2;

// A light knob on a soft spring goes a little past its end point and comes back.
const knobSpring = { mass: 0.6, damping: 10, stiffness: 230 };
const pressSpring = { mass: 0.4, damping: 14, stiffness: 320 };
const panelSpring = { mass: 0.7, damping: 15, stiffness: 190 };
const colorFade = { transitionProperty: "backgroundColor", transitionDuration: 220 } as const;

/** Limits a number to the range 0 to 1. A spring goes past its end points, a fade must not. */
function clamp01(value: number): number {
  "worklet";
  return Math.min(Math.max(value, 0), 1);
}

/**
 * Gives an animated value that follows `target` with a spring.
 *
 * @example
 * const turn = useSpring(isOpen ? 1 : 0, panelSpring); // moves from 0 to 1 when isOpen changes
 */
function useSpring(target: number, spring: typeof knobSpring) {
  const value = useSharedValue(target);
  useEffect(() => {
    value.set(withSpring(target, spring));
  }, [target, spring, value]);
  return value;
}

/**
 * A switch that feels like a physical part.
 * - Pointer over it: the knob starts to flatten, so you see that it reacts.
 * - Press: the knob becomes a low, wide pill and moves off its end, and the track turns blue.
 * - Release: the pill moves across on a spring at once, presses against the far end, and springs
 *   back to a circle. The track fades to its new colour.
 *
 * @example
 * <AnimatedSwitch label="Staging VPN" value={isOn} onColor="#128a52" onChange={setIsOn} />
 */
function AnimatedSwitch({
  label,
  value,
  onColor,
  onChange,
}: {
  label: string;
  value: boolean;
  onColor: string;
  onChange: (value: boolean) => void;
}) {
  const colors = useColors();
  const [isHovered, setIsHovered] = useState(false);
  const [isPressed, setIsPressed] = useState(false);
  // The value at the last press. Until the real value changes, the knob shows the wanted value,
  // so it moves at the click and does not wait for the answer of the core.
  const [pressedFrom, setPressedFrom] = useState<boolean | undefined>(undefined);
  const shownValue = pressedFrom === value ? !value : value;

  // If the core refuses the change, the knob goes back after a short time.
  useEffect(() => {
    if (pressedFrom === undefined) return;
    const timer = setTimeout(() => setPressedFrom(undefined), 2000);
    return () => clearTimeout(timer);
  }, [pressedFrom]);

  const position = useSpring(shownValue ? 1 : 0, knobSpring);
  const grip = useSpring(isPressed ? 1 : isHovered ? 0.3 : 0, pressSpring);

  const knobStyle = useAnimatedStyle(() => {
    const travelled = clamp01(position.value);
    // The knob is longest at the middle of its travel, like a drop that is pulled across.
    const pull = Math.sin(Math.PI * travelled);
    // The spring goes past the end. The knob does not leave the track: it presses against the
    // end, so it gets shorter and a little taller, and then it springs back to a circle.
    const squash = Math.abs(position.value - travelled);
    const width = knobSize + grip.value * 11 + pull * 7 - squash * 14;
    const restX = travelled * (knobRoom - width);
    const centreX = (knobRoom - width) / 2;
    return {
      width,
      transform: [
        // A pressed knob moves a little off its end, toward the centre.
        { translateX: restX + (centreX - restX) * grip.value * 0.35 },
        { scaleY: 1 - grip.value * 0.26 - pull * 0.08 + squash * 0.5 },
      ],
    };
  });
  const onTrackStyle = useAnimatedStyle(() => ({ opacity: clamp01(position.value) }));
  const gripTrackStyle = useAnimatedStyle(() => ({ opacity: clamp01(grip.value * 1.4 - 0.4) }));

  return (
    <Pressable
      accessibilityRole="switch"
      accessibilityLabel={label}
      accessibilityState={{ checked: value }}
      hitSlop={6}
      onHoverIn={() => setIsHovered(true)}
      onHoverOut={() => setIsHovered(false)}
      onPressIn={() => setIsPressed(true)}
      onPressOut={() => setIsPressed(false)}
      onPress={() => {
        setPressedFrom(value);
        onChange(!value);
      }}
    >
      <View style={[styles.track, { backgroundColor: colors.fillStrong }]}>
        {/* The "on" colour lies over the grey track and fades in with the knob. */}
        <Animated.View style={[StyleSheet.absoluteFill, onTrackStyle]}>
          <Animated.View style={[styles.trackFill, { backgroundColor: onColor }, colorFade]} />
        </Animated.View>
        {/* The blue of a pressed switch lies over both. */}
        <Animated.View
          style={[
            styles.trackFill,
            StyleSheet.absoluteFill,
            { backgroundColor: colors.accent },
            gripTrackStyle,
          ]}
        />
        <View style={[styles.trackFill, StyleSheet.absoluteFill, styles.trackShade]} />
        <Animated.View style={[styles.knob, knobStyle]} />
      </View>
    </Pressable>
  );
}

/** The small arrow of a row. It turns a quarter with a spring when the row opens. */
function Chevron({ isOpen, color }: { isOpen: boolean; color: string }) {
  const turn = useSpring(isOpen ? 1 : 0, knobSpring);
  const style = useAnimatedStyle(() => ({ transform: [{ rotate: `${turn.value * 90}deg` }] }));
  return <Animated.Text style={[styles.chevron, { color }, style]}>›</Animated.Text>;
}

/**
 * Opens and closes its content with a spring. The content fades and slides in as the space
 * grows. It is removed after it closes, so a hidden button cannot get the keyboard focus.
 *
 * @example
 * <Collapsible isOpen={isOpen}><Text>Details</Text></Collapsible>
 */
function Collapsible({ isOpen, children }: { isOpen: boolean; children: ReactNode }) {
  const [isMounted, setIsMounted] = useState(isOpen);
  const [contentHeight, setContentHeight] = useState(0);
  const height = useSpring(isOpen ? contentHeight : 0, panelSpring);

  // Mount at once on open. On close, wait for the spring to rest, then remove the content.
  if (isOpen && !isMounted) setIsMounted(true);
  useEffect(() => {
    if (isOpen) return;
    const timer = setTimeout(() => setIsMounted(false), 500);
    return () => clearTimeout(timer);
  }, [isOpen]);

  const panelStyle = useAnimatedStyle(() => ({ height: Math.max(height.value, 0) }));
  const contentStyle = useAnimatedStyle(() => {
    const shown = contentHeight > 0 ? clamp01(height.value / contentHeight) : 0;
    return { opacity: shown, transform: [{ translateY: (shown - 1) * 8 }] };
  });

  return (
    <Animated.View style={[styles.collapsible, panelStyle]}>
      {isMounted && (
        // The content has its natural height, so this view can measure it.
        <Animated.View
          style={[styles.collapsibleContent, contentStyle]}
          onLayout={(event) => setContentHeight(event.nativeEvent.layout.height)}
        >
          {children}
        </Animated.View>
      )}
    </Animated.View>
  );
}

/** The "add a profile" bar: import from a Pritunl link, or from an .ovpn file (web view only). */
const AddProfile = observer(function AddProfile() {
  const colors = useColors();
  const isImporting = vpnStore.view?.importing ?? false;
  return (
    <View style={[styles.surface, styles.addBar, { backgroundColor: colors.surface }]}>
      <View style={styles.line}>
        <TextInput
          accessibilityLabel="Pritunl link"
          autoCapitalize="none"
          autoCorrect={false}
          placeholder="pritunl://vpn.example.com/ku/…"
          placeholderTextColor={colors.ink3}
          style={[styles.input, { backgroundColor: colors.fill, color: colors.ink }]}
          value={vpnStore.linkDraft}
          onChangeText={(text) => vpnStore.setLinkDraft(text)}
          onSubmitEditing={() => void vpnStore.importLink()}
        />
        <Button
          label={isImporting ? "Importing…" : "Import link"}
          look="accent"
          disabled={isImporting}
          onPress={() => void vpnStore.importLink()}
        />
        {Platform.OS === "web" && (
          <>
            <Text style={[styles.small, { color: colors.ink3 }]}>or</Text>
            <Button label="Choose an .ovpn file…" onPress={chooseProfileFile} />
          </>
        )}
      </View>
      <Text style={[styles.small, { color: colors.ink3 }]}>
        A link adds each profile that it holds, and it replaces a profile that has the same name.
      </Text>
    </View>
  );
});

/** The domain editor of a profile. It shows only after a press on "Edit". */
const DomainEditor = observer(function DomainEditor({
  profile,
  onDone,
}: {
  profile: VpnProfile;
  onDone: () => void;
}) {
  const colors = useColors();
  const { id } = profile;
  return (
    <View style={styles.editor}>
      {profile.domains.map((entry) => (
        <View key={`${entry.source}:${entry.domain}`} style={styles.line}>
          <Text style={[styles.body, styles.grow, { color: colors.ink }]}>{entry.domain}</Text>
          {entry.source === "company" ? (
            <AnimatedSwitch
              label={`Use ${entry.domain}`}
              value={entry.enabled}
              onColor={colors.accent}
              onChange={(enabled) => void vpnStore.setDomainEnabled(id, entry.domain, enabled)}
            />
          ) : (
            <Button
              label="Remove"
              look="text"
              onPress={() => void vpnStore.removeDomain(id, entry.domain)}
            />
          )}
        </View>
      ))}
      <View style={styles.line}>
        <TextInput
          accessibilityLabel={`New domain for ${id}`}
          autoCapitalize="none"
          autoCorrect={false}
          placeholder="example.com"
          placeholderTextColor={colors.ink3}
          style={[styles.input, { backgroundColor: colors.surface, color: colors.ink }]}
          value={vpnStore.draftFor(id)}
          onChangeText={(text) => vpnStore.setDraft(id, text)}
          onSubmitEditing={() => void vpnStore.addDomain(id, vpnStore.draftFor(id))}
        />
        <Button
          label="Add"
          look="onInset"
          onPress={() => void vpnStore.addDomain(id, vpnStore.draftFor(id))}
        />
      </View>
      <View style={styles.line}>
        <Button
          label="Reset to company list"
          look="text"
          onPress={() => void vpnStore.resetDomains(id)}
        />
        <View style={styles.grow} />
        <Button label="Done" look="textAccent" onPress={onDone} />
      </View>
    </View>
  );
});

/**
 * One profile: a row with the name, status, DNS servers and the connect switch. A press on the
 * row opens the details: the domains (quiet text until "Edit") and removal.
 */
const ProfileRow = observer(function ProfileRow({ profile }: { profile: VpnProfile }) {
  const colors = useColors();
  const isWide = useWindowDimensions().width > 560;
  const [isOpen, setIsOpen] = useState(false);
  const [isEditing, setIsEditing] = useState(false);
  const { id, status } = profile;
  const isActive = status.kind === "connecting" || status.kind === "connected";
  const enabledDomains = profile.domains.filter((entry) => entry.enabled);
  const offCount = profile.domains.length - enabledDomains.length;
  const color = statusColor(status.kind, colors);

  return (
    <View>
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={`Details of ${id}`}
        accessibilityState={{ expanded: isOpen }}
        onPress={() => setIsOpen(!isOpen)}
        style={[styles.row, isOpen && styles.rowOpen, isOpen && { backgroundColor: colors.inset }]}
      >
        <View style={styles.grow}>
          <Text numberOfLines={1} style={[styles.name, { color: colors.ink }]}>
            {id}
          </Text>
          {status.kind === "failed" && (
            <Text numberOfLines={1} style={[styles.small, { color: colors.down }]}>
              {status.reason}
            </Text>
          )}
        </View>
        <View style={[styles.line, styles.statusCell]}>
          <View style={[styles.dot, { backgroundColor: color }]} />
          <Text style={[styles.body, { color }]}>{statusLabels[status.kind]}</Text>
        </View>
        {isWide && (
          <Text numberOfLines={1} style={[styles.body, styles.dnsCell, { color: colors.ink2 }]}>
            {status.kind === "connected" && profile.dnsServers.length > 0
              ? profile.dnsServers.join(", ")
              : "—"}
          </Text>
        )}
        <AnimatedSwitch
          label={`${id} VPN`}
          value={isActive}
          onColor={status.kind === "connecting" ? colors.warn : colors.up}
          onChange={() => void (isActive ? vpnStore.disconnect(id) : vpnStore.connect(id))}
        />
        <Chevron isOpen={isOpen} color={colors.ink3} />
      </Pressable>

      <Collapsible isOpen={isOpen}>
        <View style={[styles.detail, { backgroundColor: colors.inset }]}>
          <View style={styles.detailLine}>
            <Text style={[styles.body, styles.term, { color: colors.ink3 }]}>Domains</Text>
            <View style={styles.grow}>
              {isEditing ? (
                <DomainEditor profile={profile} onDone={() => setIsEditing(false)} />
              ) : (
                <View style={[styles.line, styles.wrap]}>
                  <Text
                    style={[
                      styles.body,
                      { color: enabledDomains.length ? colors.ink2 : colors.ink3 },
                    ]}
                  >
                    {enabledDomains.map((entry) => entry.domain).join(", ") ||
                      "None. No name uses this VPN."}
                    {offCount > 0 && <Text style={{ color: colors.ink3 }}> · {offCount} off</Text>}
                  </Text>
                  <Button label="Edit" look="textAccent" onPress={() => setIsEditing(true)} />
                </View>
              )}
            </View>
          </View>
          <View style={styles.detailLine}>
            <Text style={[styles.body, styles.term, { color: colors.ink3 }]}>Profile</Text>
            {vpnStore.removalAsked === id ? (
              <View style={[styles.line, styles.wrap, styles.grow]}>
                <Text style={[styles.body, { color: colors.ink2 }]}>
                  Remove this profile and its saved keys?
                </Text>
                <Button
                  label="Cancel"
                  look="onInset"
                  onPress={() => vpnStore.askRemoval(undefined)}
                />
                <Button
                  label="Remove"
                  look="danger"
                  onPress={() => void vpnStore.removeProfile(id)}
                />
              </View>
            ) : (
              <View style={[styles.line, styles.grow]}>
                <Button
                  label="Remove profile"
                  look="textDanger"
                  disabled={isActive}
                  onPress={() => vpnStore.askRemoval(id)}
                />
                {isActive && (
                  <Text style={[styles.body, { color: colors.ink3 }]}>Disconnect first.</Text>
                )}
              </View>
            )}
          </View>
        </View>
      </Collapsible>
    </View>
  );
});

/** The whole screen: the top bar, the VPN profile list and the "add a profile" bar. */
const App = observer(function App() {
  const colors = useColors();
  const [isAdding, setIsAdding] = useState(false);
  const { view } = vpnStore;
  const profiles = view?.profiles ?? [];
  const hasNoProfiles = view?.profiles.length === 0;
  const connectedCount = profiles.filter((profile) => profile.status.kind === "connected").length;
  const errors = [themeStore.error, view?.error, vpnStore.commandError].filter(Boolean);

  return (
    <ScrollView style={{ backgroundColor: colors.bg }} contentContainerStyle={styles.page}>
      <View style={[styles.line, styles.bar]}>
        <Text accessibilityRole="header" style={[styles.name, { color: colors.ink }]}>
          Control Plane
        </Text>
        <View style={styles.grow} />
        {profiles.length > 0 && (
          <Text style={[styles.small, { color: connectedCount > 0 ? colors.up : colors.ink3 }]}>
            {connectedCount} of {profiles.length} connected
          </Text>
        )}
        <Button
          label="◐"
          look="text"
          disabled={themeStore.theme === undefined}
          onPress={() => void themeStore.toggle()}
        />
      </View>

      <View style={[styles.line, styles.head]}>
        <Text accessibilityRole="header" style={[styles.title, { color: colors.ink }]}>
          VPN profiles
        </Text>
        <View style={styles.grow} />
        {!hasNoProfiles && (
          <Button
            label={isAdding ? "Close" : "Add profile"}
            look={isAdding ? "fill" : "accent"}
            onPress={() => setIsAdding(!isAdding)}
          />
        )}
      </View>

      {errors.map((error) => (
        <Text
          key={error}
          accessibilityRole="alert"
          style={[styles.alert, { color: colors.down, backgroundColor: colors.downBg }]}
        >
          {error}
        </Text>
      ))}
      {(isAdding || hasNoProfiles) && <AddProfile />}

      <View style={[styles.surface, styles.list, { backgroundColor: colors.surface }]}>
        {!view && <Text style={[styles.note, { color: colors.ink3 }]}>Loading VPN profiles…</Text>}
        {hasNoProfiles && (
          <Text style={[styles.note, { color: colors.ink3 }]}>
            No profiles yet. Paste a Pritunl link or choose a file above.
          </Text>
        )}
        {profiles.map((profile) => (
          <ProfileRow key={profile.id} profile={profile} />
        ))}
      </View>
      <Text style={[styles.small, styles.foot, { color: colors.ink3 }]}>
        A name that ends in a domain of a profile uses the VPN of that profile. All other names use
        your normal DNS.
      </Text>
    </ScrollView>
  );
});

export default App;

const styles = StyleSheet.create({
  page: {
    width: "100%",
    maxWidth: 760,
    alignSelf: "center",
    paddingHorizontal: 16,
    paddingBottom: 16,
  },
  line: { flexDirection: "row", alignItems: "center", gap: 8 },
  wrap: { flexWrap: "wrap" },
  grow: { flex: 1, minWidth: 0 },
  bar: { height: 48, gap: 16 },
  head: { minHeight: 28, marginTop: 8, marginBottom: 12 },
  title: { fontSize: 16, fontWeight: "600" },
  name: { fontSize: 13, fontWeight: "500" },
  body: { fontSize: 12.5 },
  small: { fontSize: 12, fontWeight: "500" },
  button: { height: 28, paddingHorizontal: 12, borderRadius: 7, justifyContent: "center" },
  buttonLabel: { fontSize: 13, fontWeight: "500" },
  input: { flex: 1, minWidth: 0, height: 28, paddingHorizontal: 10, borderRadius: 7, fontSize: 13 },
  alert: {
    marginBottom: 12,
    paddingVertical: 7,
    paddingHorizontal: 12,
    borderRadius: 8,
    fontSize: 12.5,
  },
  surface: { borderRadius: 10 },
  addBar: { padding: 12, gap: 8, marginBottom: 12 },
  list: { padding: 6 },
  note: { paddingVertical: 24, textAlign: "center", fontSize: 12 },
  row: {
    flexDirection: "row",
    alignItems: "center",
    gap: 14,
    minHeight: 42,
    paddingHorizontal: 10,
    borderRadius: 7,
  },
  rowOpen: { borderBottomLeftRadius: 0, borderBottomRightRadius: 0 },
  statusCell: { width: 110, gap: 7 },
  dnsCell: { width: 100 },
  dot: { width: 7, height: 7, borderRadius: 4 },
  chevron: { width: 14, textAlign: "center", fontSize: 14 },
  track: {
    width: trackWidth,
    height: knobSize + trackPadding * 2,
    padding: trackPadding,
    borderRadius: 12,
  },
  trackFill: { flex: 1, borderRadius: 12 },
  // A soft shadow inside the top edge makes the track look cut into the surface.
  trackShade: { boxShadow: "inset 0 1px 3px rgba(0, 0, 0, 0.18)" },
  // A drop shadow below and a soft dark edge inside the bottom make the knob look round.
  knob: {
    width: knobSize,
    height: knobSize,
    borderRadius: knobSize / 2,
    backgroundColor: "#ffffff",
    boxShadow:
      "0 3px 5px rgba(0, 0, 0, 0.26), 0 1px 1px rgba(0, 0, 0, 0.16), inset 0 -2px 3px rgba(0, 0, 0, 0.1)",
  },
  collapsible: { overflow: "hidden" },
  collapsibleContent: { position: "absolute", top: 0, left: 0, right: 0, paddingBottom: 6 },
  detail: {
    gap: 6,
    paddingHorizontal: 10,
    paddingTop: 4,
    paddingBottom: 12,
    borderBottomLeftRadius: 7,
    borderBottomRightRadius: 7,
  },
  detailLine: { flexDirection: "row", gap: 12 },
  term: { width: 84 },
  editor: { gap: 4, maxWidth: 380 },
  foot: { marginTop: 12, marginHorizontal: 2, fontWeight: "400" },
});
