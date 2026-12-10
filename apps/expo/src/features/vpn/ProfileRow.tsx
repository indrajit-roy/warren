import { observer } from "mobx-react-lite";
import { useState } from "react";
import { Pressable, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { vpnStore, type VpnProfile } from "@warren/core/vpn-store";
import { AsyncSwitch, type SwitchPhase } from "../../common/AsyncSwitch";
import { Button } from "../../common/Button";
import { Collapsible } from "../../common/Collapsible";
import { colorFade, turnSpring, useSpring } from "../../common/motion";
import { shared, uiFont, useColors } from "../../common/theme";
import { DomainEditor } from "./DomainEditor";

type StatusKind = VpnProfile["status"]["kind"];
const statusMeta: Record<StatusKind, { label: string; phase: SwitchPhase }> = {
  off: { label: "Off", phase: "idle" },
  connecting: { label: "Connecting…", phase: "busy" },
  connected: { label: "Connected", phase: "idle" },
  failed: { label: "Failed", phase: "failed" },
};

export const ProfileRow = observer(function ProfileRow({ profile }: { profile: VpnProfile }) {
  const colors = useColors();
  const [isOpen, setIsOpen] = useState(false);
  const [isEditing, setIsEditing] = useState(false);
  // Grey highlight shows only on pointer hover, not merely because the row is expanded.
  const [isHovered, setIsHovered] = useState(false);
  const turn = useSpring(isOpen ? 1 : 0, turnSpring);
  const chevronStyle = useAnimatedStyle(() => ({
    transform: [{ rotate: `${turn.value * 90}deg` }],
  }));

  const { id, status } = profile;
  const isActive = status.kind === "connecting" || status.kind === "connected";
  const enabledDomains = profile.domains.filter((entry) => entry.enabled);
  const offCount = profile.domains.length - enabledDomains.length;
  const statusColor = {
    off: colors.ink2,
    connecting: colors.warn,
    connected: colors.up,
    failed: colors.down,
  }[status.kind];
  const statusDetail =
    status.kind === "failed"
      ? status.reason
      : status.kind === "connected" && profile.dnsServers.length > 0
        ? `DNS ${profile.dnsServers.join(", ")}`
        : undefined;

  return (
    <Animated.View
      testID={`vpn-profile:${id}`}
      onPointerEnter={() => setIsHovered(true)}
      onPointerLeave={() => setIsHovered(false)}
      style={[
        styles.profile,
        { backgroundColor: isHovered ? colors.hover : "transparent" },
        colorFade,
      ]}
    >
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={`Details of ${id}`}
        aria-expanded={isOpen}
        onPress={() => setIsOpen(!isOpen)}
        testID="vpn-row"
        style={styles.row}
      >
        <View style={shared.grow}>
          <Text numberOfLines={1} style={[shared.name, { color: colors.title }]}>
            {id}
          </Text>
          <Text numberOfLines={1} style={[shared.small, { color: colors.ink2 }]}>
            <Text testID="vpn-status" style={{ color: statusColor }}>
              {statusMeta[status.kind].label}
            </Text>
            {statusDetail !== undefined && ` · ${statusDetail}`}
          </Text>
        </View>
        <AsyncSwitch
          label={`${id} VPN`}
          value={isActive}
          phase={statusMeta[status.kind].phase}
          onColor={colors.upTrack}
          testID="vpn-connect"
          onChange={() => void (isActive ? vpnStore.disconnect(id) : vpnStore.connect(id))}
        />
        <Animated.Text style={[styles.chevron, { color: colors.ink3 }, chevronStyle]}>
          ›
        </Animated.Text>
      </Pressable>

      <Collapsible isOpen={isOpen}>
        <View style={styles.detail}>
          <View style={styles.detailLine}>
            <Text style={[shared.body, styles.term, { color: colors.ink2 }]}>Domains</Text>
            <View style={shared.grow}>
              {isEditing ? (
                <DomainEditor profile={profile} onDone={() => setIsEditing(false)} />
              ) : (
                <View style={[shared.line, shared.wrap, styles.valueLine]}>
                  <Text
                    style={[
                      shared.body,
                      styles.valueText,
                      { color: enabledDomains.length ? colors.ink : colors.ink2 },
                    ]}
                  >
                    {enabledDomains.map((e) => e.domain).join(", ") ||
                      "None. No name uses this VPN."}
                    {offCount > 0 && <Text style={{ color: colors.ink2 }}> · {offCount} off</Text>}
                  </Text>
                  <Button
                    label="Edit"
                    look="textAccent"
                    testID="vpn-edit"
                    onPress={() => setIsEditing(true)}
                  />
                </View>
              )}
            </View>
          </View>
          <View style={styles.detailLine}>
            <Text style={[shared.body, styles.term, { color: colors.ink2 }]}>Profile</Text>
            {vpnStore.removalAsked === id ? (
              <View style={[shared.line, shared.wrap, shared.grow, styles.valueLine]}>
                <Text style={[shared.body, { color: colors.ink }]}>
                  Remove this profile and its saved keys?
                </Text>
                <Button label="Cancel" look="fill" onPress={() => vpnStore.askRemoval(undefined)} />
                <Button
                  label="Remove"
                  look="danger"
                  onPress={() => void vpnStore.removeProfile(id)}
                />
              </View>
            ) : (
              <View style={[shared.line, shared.grow, styles.valueLine]}>
                <Button
                  label="Remove profile"
                  look="textDanger"
                  disabled={isActive}
                  onPress={() => vpnStore.askRemoval(id)}
                />
                {isActive && (
                  <Text style={[shared.body, { color: colors.ink2 }]}>Disconnect first.</Text>
                )}
              </View>
            )}
          </View>
        </View>
      </Collapsible>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  row: {
    flexDirection: "row",
    alignItems: "center",
    gap: 14,
    minHeight: 58,
    paddingHorizontal: 12,
  },
  chevron: { ...uiFont, width: 14, textAlign: "center", fontSize: 14 },
  profile: { borderRadius: 12 },
  detail: { gap: 6, paddingHorizontal: 12, paddingBottom: 8 },
  detailLine: { flexDirection: "row", gap: 12 },
  // 26px line height aligns each label with the first line of its value.
  term: { width: 76, lineHeight: 26 },
  valueLine: { minHeight: 26, columnGap: 14 },
  valueText: { lineHeight: 20, paddingVertical: 3 },
});
