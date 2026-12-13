Feature: Tag a scenario
  People allowed to write in a project tag the scenarios of its draft features with the tags of
  the project.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And the project "Rocket" has the tag "urgent" coloured "#ff0000"
    And the project "Rocket" has the tag "billing" coloured "#00ff00"
    And Alice created the private project "Shuttle"
    And the project "Shuttle" has the tag "legacy" coloured "#0000ff"
    And "Sign up" has the scenario "Signing up"

  Scenario: Tagging a scenario
    Given I am signed in as Alice
    When I want to tag the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
      | tag      | urgent     |
    And I want to tag the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
      | tag      | billing    |
    Then the answer contains:
      | scenarios' tags | urgent, billing |

  Scenario: A scenario cannot have the same tag twice
    Given I am signed in as Alice
    When I want to tag the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
      | tag      | urgent     |
    And I want to tag the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
      | tag      | urgent     |
    Then it fails because the scenario is already tagged

  Scenario: Tags of another project cannot be used
    Given I am signed in as Alice
    When I want to tag the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
      | tag      | legacy     |
    Then it fails because the tag does not exist

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to tag the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
      | tag      | urgent     |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to tag the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
      | tag      | urgent     |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to tag the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
      | tag      | urgent     |
    Then it fails because the project is archived
