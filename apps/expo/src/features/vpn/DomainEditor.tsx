import { observer } from "mobx-react-lite";
import { StyleSheet, Text, TextInput, View } from "react-native";
import type { VpnProfile } from "@control-plane/core/vpn-store";
import { vpnStore } from "@control-plane/core/vpn-store";
import { Button } from "../../common/Button";
import { Checkbox } from "../../common/Checkbox";
import { shared } from "../../common/styles";

import { useColors } from "../../common/theme";

/**
 * The domain editor of a profile. It shows only after a press on "Edit". Each domain has a
 * check box that turns it on or off. A domain that the user added can also be removed.
 */
export const DomainEditor = observer(function DomainEditor({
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
      <View>
        {profile.domains.map((entry) => (
          <View key={`${entry.source}:${entry.domain}`} style={shared.line}>
            <Checkbox
              label={`Use ${entry.domain}`}
              value={entry.enabled}
              onChange={(enabled) => void vpnStore.setDomainEnabled(id, entry.domain, enabled)}
            >
              <Text
                numberOfLines={1}
                style={[shared.body, { color: entry.enabled ? colors.ink : colors.ink3 }]}
              >
                {entry.domain}
              </Text>
            </Checkbox>
            {entry.source === "company" ? (
              <Text style={[shared.body, { color: colors.ink3 }]}>company</Text>
            ) : (
              <Button
                label="Remove"
                look="text"
                onPress={() => void vpnStore.removeDomain(id, entry.domain)}
              />
            )}
          </View>
        ))}
      </View>
      <View style={shared.line}>
        <TextInput
          accessibilityLabel={`New domain for ${id}`}
          autoCapitalize="none"
          autoCorrect={false}
          placeholder="example.com"
          placeholderTextColor={colors.ink3}
          style={[shared.input, { backgroundColor: colors.fill, color: colors.ink }]}
          value={vpnStore.draftFor(id)}
          onChangeText={(text) => vpnStore.setDraft(id, text)}
          onSubmitEditing={() => void vpnStore.addDomain(id, vpnStore.draftFor(id))}
        />
        <Button
          label="Add"
          look="fill"
          onPress={() => void vpnStore.addDomain(id, vpnStore.draftFor(id))}
        />
      </View>
      <View style={shared.line}>
        <Button
          label="Reset to company list"
          look="text"
          onPress={() => void vpnStore.resetDomains(id)}
        />
        <View style={shared.grow} />
        <Button label="Done" look="textAccent" onPress={onDone} />
      </View>
    </View>
  );
});

const styles = StyleSheet.create({ editor: { gap: 8, maxWidth: 380 } });
