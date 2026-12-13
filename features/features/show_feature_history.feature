Feature: Show the history of a feature
  People allowed to read a project read the history of its features: every change, oldest first,
  with when it happened and who made it. Anyone may read the history of the features of a public
  project. A change made by someone whose account is closed, or carried over from the former
  Dentest, has no author.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Carol    |
    And Alice created the private project "Rocket"
    And Alice created the public project "Shuttle"
    And Bob is a member of the project "Rocket" with the permission write
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "root of Shuttle" contains the folder "Docs"
    And "Docs" contains the feature "Launch"

  Scenario: Reading the history of a feature
    Given the feature "Sign up" is live
    When Bob wants to return the feature to draft with:
      | feature | Sign up |
    And Bob wants to show the feature history with:
      | feature | Sign up |
    Then the answer lists:
      | event                 | author |
      | CreateFeature         | Alice  |
      | MarkFeatureReadyToDev | Alice  |
      | MarkFeatureLive       | Alice  |
      | ReturnFeatureToDraft  | Bob    |

  Scenario: The history tells what each change was
    When Bob wants to rename the feature with:
      | feature | Sign up |
      | title   | Sign in |
    And Bob wants to show the feature history with:
      | feature | Sign up |
    Then the answer lists:
      | event         | author | details' title |
      | CreateFeature | Alice  | Sign up        |
      | RenameFeature | Bob    | Sign in        |

  Scenario: Changes made by someone whose account is closed have no author
    When Bob wants to rename the feature with:
      | feature | Sign up |
      | title   | Sign in |
    And Bob wants to close my account
    And Alice wants to show the feature history with:
      | feature | Sign up |
    Then the answer lists:
      | event         | author  |
      | CreateFeature | Alice   |
      | RenameFeature | nothing |

  Scenario: People outside a private project cannot read the history of its features
    Given I am signed in as Carol
    When I want to show the feature history with:
      | feature | Sign up |
    Then it fails because I am not allowed to read the project

  Scenario: Anyone may read the history of the features of a public project
    Given I am not signed in
    When I want to show the feature history with:
      | feature | Launch |
    Then the answer lists:
      | event         | author |
      | CreateFeature | Alice  |

  Scenario: The history of a deleted feature is gone
    Given I am signed in as Alice
    When I want to delete the feature with:
      | feature | Sign up |
    And I want to show the feature history with:
      | feature | Sign up |
    Then it fails because the feature does not exist
